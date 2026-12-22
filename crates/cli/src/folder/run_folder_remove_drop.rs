//! run_folder_remove_drop: `ccwuji folder remove <path> --drop`, a request folder dropped whether or not its branch
//! joined: what remove would lose (the unjoined branch, unsaved work snapshotted first) kept under
//! refs/wuji/dropped/<zone>/<request>/<op id>/, then the folder, its branch and its snapshot ref gone (SPEC-cli 05).
//! No sibling test: it takes a real lock and runs git, snapshot and folders; request_dropped_report_tests,
//! partner_of_report_tests, folder_removed_report_tests, not_removed_report_tests, with_set_aside_left_tests and
//! set_aside_answer_tests cover its decisions. crates/cli/tests/folder_runs/run_folder_remove_drop_tests.rs covers it
//! through the binary: an unjoined saved folder dropped with its branch kept; an unjoined unsaved one with its branch
//! and a fresh snapshot kept; an unjoined gone one dropped as gone; a joined saved one answered as remove answers;
//! remaining attempts refused exit 3 before any snapshot; a zone folder refused exit 3; --drop twice exit 2.
//! drop_partner_of_tests.rs: a request held as a partner refused exit 3 naming the holder, nothing else changed, a
//! snapshot taken first named.

use std::path::{Path, PathBuf};

use folders::{
    attempts_left, drop_request_set_aside, folder_presence, Dropped, FolderError, FolderKind, FolderRecord, Presence,
    Removed, SetAside,
};
use gitio::{Git, Worktree};
use oplog::LockName;
use snapshot::{snapshot_folder, SnapshotTarget};

use super::{
    folder_error_report, folder_removed_report, not_removed_report, partner_of_report, remove_saved_state,
    request_dropped_report, set_aside_locked, snapshot_moved_lines,
};
use crate::config::{snapshot_settings_for, with_receipts, Config};
use crate::join::{moved_before, snapshot_failure};
use crate::opkey::op_key;
use crate::report::{failure_report, Report};
use crate::save::snapshot_target_for;
use crate::shell::ShellContext;

const VERB: &str = "folder";

/// `entry`, `record` and `presence` (Present or Gone) are what run_folder_remove found; `git` runs in `common`. A zone
/// or attempt record is refused (ZoneFolder, AttemptFolder) before any lock. Under join-<zone> after recover, keyed by
/// --key or op_key("folder-remove-drop", the folder): attempts left are AttemptsRemain; saved and the cap-refused
/// files are remove_saved_state's (a refused file is NotRemovedUnsaved with the cap, before any snapshot). A present
/// folder not saved is snapshotted (its own op). Then folders' drop_request_set_aside with the config's receipts; its
/// error is not_removed_report's, its lines snapshot_moved_lines', closed but for RemovedRefsLeft and StepRefused.
/// PartnerOf is partner_of_report (each holder present by folder_presence), Nothing remove's folder_removed_report,
/// Kept request_dropped_report. set_aside_locked answers for the folder set aside (set_aside_left an object, or null):
/// with the lock released, finish_set_aside and with_set_aside_left. When the release fails, the drop's lines then the
/// release's, with the release's exit and next, the folder named as left undeleted and `, then ccwuji sweep` after
/// the next.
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
            return set_aside_locked(git, common, &lock, &key, VERB, false, || {
                drop_under_lock(git, config, &folder, record, &target, &presence)
            });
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
    let (saved, refused) = remove_saved_state(git, folder, Some(target), record.kind, present, &settings)?;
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
        // RemovedRefsLeft: the folder was removed; StepRefused claims no "nothing changed" (SPEC-cli 05).
        let closes = !matches!(error, FolderError::RemovedRefsLeft { .. } | FolderError::StepRefused { .. });
        let report = not_removed_report("remove", &error);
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
