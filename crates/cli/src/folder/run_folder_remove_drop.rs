use std::path::{Path, PathBuf};
use std::time::Duration;

use folders::{attempts_left, drop_request_set_aside, folder_presence};
use gitio::Git;
use snapshot::snapshot_folder;
use wuji_api::GitFolder;
use verbs::config::{snapshot_settings_for, with_receipts, Config};
use verbs::join::snapshot_failure;
use verbs::lock::{locked_act_waiting, set_aside_lock_fault, NOTHING_SET_ASIDE};
use verbs::opkey::op_key;
use verbs::report::{failure_report, Report};
use wuji_system::System;
use wuji_types::{
    Dropped, FolderError, FolderKind, FolderRecord, LockName, Presence, Removed, SetAside, SnapshotTarget, Worktree,
};

use super::{
    folder_error_report, folder_removed_report, not_removed_report, partner_of_report, remove_saved_state,
    request_dropped_report, set_aside_locked, snapshot_moved_lines,
};
use crate::join::moved_before;
use crate::lock::{folder_wait, wait_notice};
use crate::moot::note_recovered;
use crate::save::snapshot_target_for;
use crate::shell::ShellContext;

const VERB: &str = "folder";

pub fn run_folder_remove_drop<L: wuji_api::LogOps>(
    context: &ShellContext,
    config: &Config,
    git: &Git,
    log: &L,
    entry: Worktree,
    record: &FolderRecord,
    presence: Presence,
) -> Report {
    let folder = entry.path;
    let refused = match record.kind {
        FolderKind::Zone => FolderError::ZoneFolder { path: folder, zone: record.zone.clone() },
        FolderKind::Attempt(k) => FolderError::AttemptFolder { path: folder, k },
        FolderKind::Request => {
            let Some(target) = snapshot_target_for(record, &context.actor) else {
                return failure_report(VERB, "the request folder's record names no request");
            };
            let key = op_key(context.args.key.as_deref(), "folder-remove-drop", &folder, &[]);
            let lock = LockName::Join(record.zone.clone());
            return set_aside_locked(log, &lock, &key, context.join_wait(), VERB, false, || {
                drop_under_lock(git, log, config, &folder, record, &target, &presence, (&key, context.folders_wait))
            });
        }
    };
    folder_error_report("remove", &refused)
}

#[allow(clippy::too_many_arguments)]
fn drop_under_lock<L: wuji_api::LogOps>(
    git: &Git,
    log: &L,
    config: &Config,
    folder: &Path,
    record: &FolderRecord,
    target: &SnapshotTarget,
    presence: &Presence,
    (key, wait): (&str, Duration),
) -> Result<(Report, Vec<SetAside>), Report> {
    let refused_by = |error: FolderError| folder_error_report("remove", &error);
    let attempts = attempts_left(git, &target.zone, &target.request).map_err(refused_by)?;
    if !attempts.is_empty() {
        return Err(refused_by(FolderError::AttemptsRemain { path: folder.to_path_buf(), attempts }));
    }
    let settings = snapshot_settings_for(config);
    let (excludes, cap) = (&settings.excludes, settings.cap_bytes);
    let present = *presence == Presence::Present;
    let (saved, refused) = remove_saved_state(git, folder, Some(target), record.kind, present, &settings)?;
    if !refused.is_empty() {
        return Err(refused_by(FolderError::NotRemovedUnsaved { path: folder.to_path_buf(), refused, cap: Some(cap) }));
    }
    let moved = match (present, saved) {
        (true, false) => {
            let outcome = snapshot_folder(&Git::new(folder), log, &System, target, excludes, cap)
                .map_err(|error| snapshot_failure(VERB, error))?;
            moved_before(false, outcome.written, "")
        }
        _ => None,
    };
    let mut closes = true;
    let (dropped, set_aside) = with_receipts(config, |receipts| {
        note_recovered(locked_act_waiting(
            log,
            &LockName::Folders,
            key,
            wait,
            &wait_notice,
            VERB,
            Some(NOTHING_SET_ASIDE),
            || {
                drop_request_set_aside(git, log, &System, folder, saved, &refused, Some(cap), receipts.0,
                    &target.actor, folder_wait(wait))
                    .map_err(|error| {
                        closes = !matches!(error, FolderError::RemovedRefsLeft { .. } | FolderError::StepRefused { .. });
                        set_aside_lock_fault(&error).unwrap_or_else(|| not_removed_report("remove", &error))
                    })
            },
        ))
    })
    .map_err(|report| {
        let closes = closes && !report.lines.iter().any(|line| line.ends_with(NOTHING_SET_ASIDE));
        Report { lines: snapshot_moved_lines(moved.as_deref(), report.lines, closes), ..report }
    })?;
    let report = match dropped {
        Dropped::PartnerOf { folders } => {
            let holders = holders_present(git, folders).map_err(|report| Report {
                lines: snapshot_moved_lines(moved.as_deref(), report.lines, true),
                ..report
            })?;
            return Err(partner_of_report(&target.zone, &target.request, &holders, moved.as_deref()));
        }
        Dropped::Nothing => {
            let removed = match presence {
                Presence::Gone { evidence } => Removed::Gone { evidence: evidence.clone(), kept: None },
                _ => Removed::Present { kept: None },
            };
            folder_removed_report(folder, record, &removed)
        }
        Dropped::Kept { branch, snapshot } => request_dropped_report(
            folder,
            &target.zone,
            &target.request,
            present,
            branch.as_deref(),
            snapshot.as_deref(),
        ),
    };
    Ok((report, set_aside))
}

fn holders_present(git: &Git, folders: Vec<PathBuf>) -> Result<Vec<(PathBuf, bool)>, Report> {
    let worktrees = git.worktree_list().map_err(|error| failure_report(VERB, &error.to_string()))?;
    Ok(folders
        .into_iter()
        .map(|path| {
            let entry = worktrees.iter().find(|entry| entry.path == path);
            let present = entry.is_some_and(|entry| matches!(folder_presence(git, &System, entry), Ok(Presence::Present)));
            (path, present)
        })
        .collect())
}
