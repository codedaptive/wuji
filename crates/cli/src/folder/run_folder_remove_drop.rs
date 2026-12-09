//! run_folder_remove_drop: `ccwuji folder remove <path> --drop`, a request folder dropped whether or not its branch
//! joined: what remove would lose (the unjoined branch, unsaved work snapshotted first) kept under
//! refs/wuji/dropped/<zone>/<request>/<op id>/, then the folder, its branch and its snapshot ref gone (SPEC-cli 05).
//! No sibling test: it takes a real lock and runs git, snapshot and folders; request_dropped_report_tests,
//! partner_of_report_tests, folder_removed_report_tests, not_removed_report_tests and with_set_aside_left_tests cover
//! its decisions. crates/cli/tests/folder_runs/run_folder_remove_drop_tests.rs covers it through the binary: an
//! unjoined saved folder dropped with its branch kept; an unjoined unsaved one with its branch and a fresh snapshot
//! kept; an unjoined gone one dropped as gone; a joined saved one answered as remove answers; remaining attempts
//! refused exit 3 before any snapshot; a zone folder refused exit 3; --drop twice exit 2. drop_partner_of_tests.rs: a
//! request held as a partner refused exit 3 naming the holder, nothing else changed, a snapshot taken first named.

use std::path::{Path, PathBuf};

use folders::{
    attempts_left, drop_request_set_aside, finish_set_aside, folder_presence, Dropped, FolderError, FolderKind,
    FolderRecord, Presence, Removed, SetAside,
};
use gitio::{Git, Worktree};
use oplog::{KillPidProbe, LockName};
use snapshot::{folder_saved_state, snapshot_folder, SnapshotTarget};

use super::{
    branch_tip_tree, folder_error_report, folder_removed_report, not_removed_report, partner_of_report,
    request_dropped_report, saved_state_failure, with_set_aside_left,
};
use crate::config::{snapshot_settings_for, with_receipts, Config};
use crate::join::{moved_before, snapshot_failure};
use crate::lock::locked_act;
use crate::opkey::op_key;
use crate::report::{failure_report, with_moved_first, Report};
use crate::save::snapshot_target_for;
use crate::shell::ShellContext;
use crate::status::is_saved;

const VERB: &str = "folder";

/// `entry`, `record` and `presence` (Present or Gone) are what run_folder_remove found; `git` runs in `common`. A zone
/// or attempt record is refused (ZoneFolder, AttemptFolder) before any lock. Under join-<zone> after recover, keyed by
/// --key or op_key("folder-remove-drop", the folder): attempts left are AttemptsRemain; a present folder's saved and
/// cap-refused files are read as remove reads them (a refused file is NotRemovedUnsaved with the cap, before any
/// snapshot); a gone one is saved. A present folder not saved is snapshotted (its own op). Then folders'
/// drop_request_set_aside with the config's receipts; its error is not_removed_report's after the moved line.
/// PartnerOf is partner_of_report (each holder present by folder_presence), Nothing remove's folder_removed_report,
/// Kept request_dropped_report; with the lock released, finish_set_aside and with_set_aside_left (an object, or null).
pub fn run_folder_remove_drop(
    context: &ShellContext,
    config: &Config,
    git: &Git,
    common: &Path,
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
            let done = locked_act(git, common, &lock, &key, &KillPidProbe, VERB, || {
                drop_under_lock(git, config, &folder, record, &target, &presence)
            });
            return match done {
                Ok((report, set_aside)) => with_set_aside_left(report, &finish_set_aside(&set_aside), false),
                Err(report) => report,
            };
        }
    };
    folder_error_report("remove", &refused)
}

fn drop_under_lock(
    git: &Git,
    config: &Config,
    folder: &Path,
    record: &FolderRecord,
    target: &SnapshotTarget,
    presence: &Presence,
) -> Result<(Report, Vec<SetAside>), Report> {
    let refused_by = |error: FolderError| folder_error_report("remove", &error);
    let attempts = attempts_left(git, &target.zone, &target.request).map_err(refused_by)?;
    if !attempts.is_empty() {
        return Err(refused_by(FolderError::AttemptsRemain { path: folder.to_path_buf(), attempts }));
    }
    let settings = snapshot_settings_for(config);
    let (excludes, cap) = (&settings.excludes, settings.cap_bytes);
    let present = *presence == Presence::Present;
    let (saved, refused): (bool, Vec<PathBuf>) = if present {
        let tip_tree = branch_tip_tree(git, &target.zone, &target.request, record.kind, VERB)?;
        let state =
            folder_saved_state(folder, target, excludes, cap).map_err(|error| saved_state_failure(target, error))?;
        (is_saved(&state.tree, &tip_tree), state.refused.into_iter().map(|file| file.path).collect())
    } else {
        // A gone folder has no files left to lose (SPEC-cli 05).
        (true, Vec::new())
    };
    if !refused.is_empty() {
        return Err(refused_by(FolderError::NotRemovedUnsaved { path: folder.to_path_buf(), refused, cap: Some(cap) }));
    }
    let moved = match (present, saved) {
        (true, false) => {
            let outcome =
                snapshot_folder(folder, target, excludes, cap).map_err(|error| snapshot_failure(VERB, error))?;
            moved_before(false, outcome.written, "")
        }
        _ => None,
    };
    let (dropped, set_aside) = with_receipts(config, |receipts| {
        drop_request_set_aside(git, folder, saved, &refused, Some(cap), receipts.0, &target.actor)
    })
    .map_err(|error| {
        let report = not_removed_report("remove", &error);
        Report { lines: with_moved_first(moved.as_deref(), report.lines), ..report }
    })?;
    let report = match dropped {
        Dropped::PartnerOf { folders } => {
            let holders = holders_present(git, folders)?;
            return Err(partner_of_report(&target.zone, &target.request, &holders, moved.as_deref()));
        }
        Dropped::Nothing => {
            let removed = match presence {
                Presence::Gone { evidence } => Removed::Gone { evidence: evidence.clone() },
                _ => Removed::Present,
            };
            folder_removed_report(folder, record, &removed)
        }
        Dropped::Kept { branch, snapshot } => {
            let (zone, request) = (&target.zone, &target.request);
            request_dropped_report(folder, zone, request, present, branch.as_deref(), snapshot.as_deref())
        }
    };
    Ok((report, set_aside))
}

/// Each holder with whether folder_presence finds it present; a holder git no longer lists is not present.
fn holders_present(git: &Git, folders: Vec<PathBuf>) -> Result<Vec<(PathBuf, bool)>, Report> {
    let worktrees = git.worktree_list().map_err(|error| failure_report(VERB, &error.to_string()))?;
    Ok(folders
        .into_iter()
        .map(|path| {
            let entry = worktrees.iter().find(|entry| entry.path == path);
            let present = entry.is_some_and(|entry| matches!(folder_presence(git, entry), Ok(Presence::Present)));
            (path, present)
        })
        .collect())
}
