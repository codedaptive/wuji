use std::path::Path;

use folders::{force_remove_set_aside, Dropped, FolderError, FolderKind, FolderRecord, Presence, Removed};
use gitio::Git;
use oplog::KillPidProbe;
use snapshot::{folder_saved_state, snapshot_folder, SnapshotTarget};
use wuji_system::System;
use wuji_types::{LockName, Worktree};

use super::{
    branch_tip_tree, folder_removed_report, force_removed_report, force_saved_state_failure, not_removed_report,
    set_aside_locked, zone_unsaved_failure,
};
use crate::config::{snapshot_settings_for, Config};
use crate::join::snapshot_failure;
use crate::lock::{folder_wait, locked_act_waiting, set_aside_lock_fault, NOTHING_SET_ASIDE};
use crate::opkey::op_key;
use crate::report::{failure_report, ExitCode, Report};
use crate::save::snapshot_target_for;
use crate::shell::ShellContext;
use crate::status::is_saved;

const VERB: &str = "folder";

#[allow(clippy::too_many_arguments)]
pub fn run_folder_remove_force<L: wuji_api::LogOps>(
    context: &ShellContext,
    config: &Config,
    git: &Git,
    log: &L,
    common: &Path,
    entry: Worktree,
    record: &FolderRecord,
    presence: Presence,
) -> Report {
    let folder = entry.path;
    let key = op_key(context.args.key.as_deref(), "folder-remove-force", &folder, &[]);
    let lock = LockName::Join(record.zone.clone());
    set_aside_locked(git, common, &lock, &key, context.join_wait(), VERB, false, || {
        let present = presence == Presence::Present;
        let saved = match (present, record.kind, snapshot_target_for(record, &context.actor)) {
            (true, FolderKind::Zone, _) => {
                let status = git.status_paths(&folder).map_err(|error| failure_report(VERB, &error.to_string()))?;
                if let Some(report) = zone_unsaved_failure(&status) {
                    return Err(report);
                }
                true
            }
            (true, _, Some(target)) => snapshot_if_unsaved(git, log, config, &folder, record, &target)?,
            _ => true,
        };
        let wait = context.folders_wait;
        let (dropped, set_aside) = locked_act_waiting(
            git,
            common,
            &LockName::Folders,
            &key,
            wait,
            &KillPidProbe,
            VERB,
            Some(NOTHING_SET_ASIDE),
            || {
                force_remove_set_aside(git, log, &System, &folder, saved, &context.actor, folder_wait(wait))
                    .map_err(|error| set_aside_lock_fault(&error).unwrap_or_else(|| not_removed_report("remove", &error)))
            },
        )?;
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
    record: &FolderRecord,
    target: &SnapshotTarget,
) -> Result<bool, Report> {
    let settings = snapshot_settings_for(config);
    let in_folder = Git::new(folder);
    let state = folder_saved_state(&in_folder, &System, target, &settings.excludes, settings.cap_bytes)
        .map_err(|error| force_saved_state_failure(target, error))?;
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
    let saved = match branch_tip_tree(git, &target.zone, &target.request, record.kind, VERB) {
        Ok(tree) => is_saved(&state.tree, &tree),
        Err(report) if report.exit == ExitCode::Refused => false,
        Err(report) => return Err(report),
    };
    if !saved {
        snapshot_folder(&in_folder, log, &System, target, &settings.excludes, settings.cap_bytes)
            .map_err(|error| snapshot_failure(VERB, error))?;
    }
    Ok(saved)
}
