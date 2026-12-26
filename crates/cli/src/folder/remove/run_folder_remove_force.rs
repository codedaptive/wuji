use std::path::Path;

use folders::force_remove_set_aside;
use gitio::Git;
use snapshot::{folder_saved_state, snapshot_folder};
use verbs::config::{snapshot_settings_for, Config};
use verbs::join::snapshot_failure;
use verbs::lock::{locked_act_waiting, set_aside_lock_fault, NOTHING_SET_ASIDE};
use verbs::opkey::op_key;
use verbs::report::{failure_report, ExitCode, Holder, Report};
use wuji_api::GitFolder;
use wuji_system::System;
use wuji_types::{
    Dropped, FolderError, FolderKind, FolderRecord, ListedRecord, LockName, Presence, Removed, SnapshotTarget, Worktree,
};

use crate::folder::{
    branch_tip_tree, folder_removed_report, force_removed_report, force_saved_state_failure,
    listed_snapshot_target, not_removed_report, removal_refused_report, set_aside_locked, zone_unsaved_failure,
};
use crate::lock::{folder_wait, join_lock_of, own_lock_of, wait_notice};
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::status::is_saved;

const VERB: &str = "folder";

pub fn run_folder_remove_force<L: wuji_api::LogOps>(
    context: &ShellContext,
    config: &Config,
    git: &Git,
    log: &L,
    entry: Worktree,
    record: &ListedRecord,
    presence: Presence,
) -> Report {
    let folder = entry.path;
    let key = op_key(context.args.key.as_deref(), "folder-remove-force", &folder, &[]);
    let join = join_lock_of(record);
    let own = own_lock_of(record);
    set_aside_locked(log, (&join, own.as_ref()), &key, context.join_wait(), VERB, false, || {
        let present = presence == Presence::Present;
        match (present, record, listed_snapshot_target(record, &context.actor)) {
            (true, ListedRecord::Folder(FolderRecord { kind: FolderKind::Zone, .. }), _) => {
                let status = git.status_paths(&folder).map_err(|error| failure_report(VERB, &error.to_string()))?;
                if let Some(report) = zone_unsaved_failure(&status) {
                    return Err(report);
                }
            }
            (true, _, Some(target)) => snapshot_if_unsaved(git, log, config, &folder, &target)?,
            _ => {}
        }
        let wait = context.folders_wait;
        let (dropped, set_aside) = note_recovered(locked_act_waiting(
            log,
            &LockName::Folders,
            &key,
            wait,
            &wait_notice,
            VERB,
            Some(NOTHING_SET_ASIDE),
            || {
                force_remove_set_aside(git, log, &System, &folder, &context.actor, folder_wait(wait))
                    .map_err(|error| set_aside_lock_fault(&error).unwrap_or_else(|| removal_refused_report(record, &error)))
            },
        ))?;
        let report = match dropped {
            Dropped::Kept { branch, snapshot } => {
                force_removed_report(&folder, record, present, branch.as_deref(), snapshot.as_deref())
            }
            Dropped::Nothing => {
                let removed = match presence {
                    Presence::Gone { evidence } => Removed::Gone { evidence, kept: None },
                    _ => Removed::Present { kept: None },
                };
                folder_removed_report(&folder, record, &removed)
            }
            Dropped::PartnerOf { .. } => failure_report(
                VERB,
                "Wuji fault: folders returned a partner refusal for --force",
            ),
        };
        Ok((report, set_aside))
    })
}

fn snapshot_if_unsaved<L: wuji_api::LogOps>(
    git: &Git,
    log: &L,
    config: &Config,
    folder: &Path,
    target: &SnapshotTarget,
) -> Result<(), Report> {
    let settings = snapshot_settings_for(config);
    let in_folder = Git::new(folder);
    let state = folder_saved_state(&in_folder, &System, target, &settings.excludes, settings.cap_bytes)
        .map_err(|error| force_saved_state_failure(target, error, Some(folder)))?;
    if !state.refused.is_empty() {
        return Err(Report {
            next: "move them out of the folder, then repeat".to_string(),
            ..not_removed_report(
                "remove",
                &FolderError::NotRemovedUnsaved {
                    path: folder.to_path_buf(),
                    refused: state.refused.into_iter().map(|file| file.path).collect(),
                    cap: Some(settings.cap_bytes),
                },
            )
        });
    }
    let saved = match branch_tip_tree(git, target, VERB) {
        Ok(tree) => is_saved(&state.tree, &tree),
        Err(report) if report.exit == ExitCode::Refused => false,
        Err(report) => return Err(report),
    };
    if !saved {
        snapshot_folder(&in_folder, log, &System, target, &settings.excludes, settings.cap_bytes)
            .map_err(|error| snapshot_failure(VERB, error, Holder::of(target), Some(folder)))?;
    }
    Ok(())
}
