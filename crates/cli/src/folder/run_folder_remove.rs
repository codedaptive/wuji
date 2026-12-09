//! run_folder_remove: `ccwuji folder remove <path>`, a joined request folder removed with its branch and its snapshot
//! ref: saved when present, removed as gone when its files are gone, refused when it cannot be reached (SPEC-cli 05);
//! a folder_saved_state refusal for an attempt folder's unborn HEAD names the try branch (attempt_head_next).
//! No sibling test: it takes a real lock and runs git, the op log, snapshot and folders; folder_removed_report_tests,
//! with_set_aside_left_tests, not_removed_report_tests, folder_refusal_tests and folder_error_why_tests cover its
//! decisions. The integration tests in crates/cli/tests/folder_runs/ cover it through the binary.
//! run_folder_remove_tests.rs: a joined, saved request folder removed with its branch and snapshot ref by a
//! folder-remove op of the actor, presence present; a joined request folder never saved removed; one whose last
//! snapshot is older than its join's folder move removed; a joined request folder deleted by hand removed as gone,
//! presence gone; one under a parent that refuses reading refused exit 3 as unreachable with nothing changed; unsaved
//! work, files equal to the last snapshot but not to the branch tip (unsaved), remaining attempts (next naming keep
//! and drop), a zone folder and an attempt folder with an unborn HEAD (next checking out the try branch) each refused
//! exit 3 with nothing removed; a present request whose branch is gone refused with missing_branch_report.
//! set_aside_remove_tests.rs: a clean removal leaves no set-aside folder, set_aside_left null; a failed deletion is
//! exit 0 with the set_aside_left line and object, next ccwuji sweep. set_aside_refusal_tests.rs: a change only git's
//! status sees refused exit 5 on a first run and its repeat. remove_receipts_joined_tests.rs: a request joined by
//! content after a zone rewrite, with receipt paths, removed.
//! Integration tests to write (not written here): a file the snapshot cap refuses counts as unsaved,
//! naming the file and the cap; a request not joined, and a snapshot ref moved under the op, the cli's why and
//! next; a join-<zone> lock held by a live pid, exit 4.

use std::path::{Path, PathBuf};

use folders::plan::attempt_branch;
use folders::{finish_set_aside, folder_presence, remove_set_aside, FolderError, Presence};
use gitio::Git;
use oplog::{KillPidProbe, LockName};
use snapshot::{folder_saved_state, SnapshotError, SnapshotTarget};

use super::{
    branch_tip_tree, folder_error_report, folder_removed_report, not_removed_report, remove_target, with_set_aside_left,
};
use crate::config::{snapshot_settings_for, with_receipts, Config};
use crate::join::snapshot_failure;
use crate::lock::locked_act;
use crate::opkey::op_key;
use crate::report::{attempt_head_next, failure_report, ExitCode, Report};
use crate::save::snapshot_target_for;
use crate::shell::ShellContext;
use crate::status::is_saved;

const VERB: &str = "folder";

/// `path` is taken from `cwd` when relative. Git runs from the common dir of the repository at `cwd`, so it has a
/// repository whether or not the folder's files are there. remove_target finds the folder's worktree entry and its
/// record before any lock (none, or no Wuji record, is exit 3 "not-a-folder"); then folders' folder_presence answers
/// first: Unreachable is folder_error_report's FolderUnreachable for the entry's path and why (exit 3, nothing
/// changed, no lock taken). Under join-<record's zone> after recover (locked_act), keyed by --key or
/// op_key("folder-remove", the folder): a present request or attempt folder's branch tip tree is read first
/// (branch_tip_tree; a missing branch is missing_branch_report, exit 3, nothing removed), then it is saved when
/// snapshot's folder_saved_state's tree, built with the config's build_dirs as folder names and its cap, equals that
/// tip tree (status's is_saved), never the snapshot ref's tree; its cap-refused files are passed as refused; a gone
/// folder has no files left to lose, so no branch or folder_saved_state is read and it is passed as saved. Then
/// folders' remove_set_aside with the cap, the config's receipts (with_receipts) and the actor; its errors are
/// not_removed_report's (MoveRefused, a change only git's status sees, exit 5). With the lock released,
/// finish_set_aside deletes the folder set aside; folder_removed_report says what was removed, present or gone, and
/// with_set_aside_left adds what could not be deleted (set_aside_left an object, or null). A folder_saved_state error
/// is snapshot_failure's report, its next attempt_head_next's when that gives one: in attempt folder k, an unborn HEAD
/// names the try branch (folders' attempt_branch), since the request's branch is not the attempt's. A try branch
/// attempt_branch cannot name leaves snapshot_failure's report as it is.
pub fn run_folder_remove(context: &ShellContext, config: &Config, cwd: &Path, path: &Path) -> Report {
    let common = match Git::new(cwd).common_dir() {
        Ok(common) => common,
        Err(error) => return failure_report(VERB, &error.to_string()),
    };
    let git = Git::new(&common);
    let (entry, record) = match remove_target(&git, &cwd.join(path), not_a_folder) {
        Ok(found) => found,
        Err(report) => return report,
    };
    let present = match folder_presence(&git, &entry) {
        Ok(Presence::Present) => true,
        Ok(Presence::Gone { .. }) => false,
        Ok(Presence::Unreachable { why }) => {
            return folder_error_report("remove", &FolderError::FolderUnreachable { path: entry.path, why })
        }
        Err(error) => return folder_error_report("remove", &error),
    };
    let folder = entry.path;
    let settings = snapshot_settings_for(config);
    let actor = &context.actor;
    let key = op_key(context.args.key.as_deref(), "folder-remove", &folder, &[]);
    let lock = LockName::Join(record.zone.clone());
    let done = locked_act(&git, &common, &lock, &key, &KillPidProbe, VERB, || {
        let (saved, refused): (bool, Vec<PathBuf>) = match snapshot_target_for(&record, actor) {
            Some(target) if present => {
                let tip_tree = branch_tip_tree(&git, &target.zone, &target.request, record.kind, VERB)?;
                let state = folder_saved_state(&folder, &target, &settings.excludes, settings.cap_bytes)
                    .map_err(|error| saved_state_failure(&target, error))?;
                (is_saved(&state.tree, &tip_tree), state.refused.into_iter().map(|file| file.path).collect())
            }
            // A gone folder has no files left to lose (SPEC-cli 05); a zone folder has no snapshot ref, and
            // folders' remove_set_aside refuses it by its kind (ZoneFolder).
            _ => (true, Vec::new()),
        };
        with_receipts(config, |receipts| {
            remove_set_aside(&git, &folder, saved, &refused, Some(settings.cap_bytes), receipts.0, actor)
        })
        .map_err(|error| not_removed_report("remove", &error))
    });
    let (removed, set_aside) = match done {
        Ok(done) => done,
        Err(report) => return report,
    };
    let left = finish_set_aside(&set_aside);
    with_set_aside_left(folder_removed_report(&folder, &record, &removed), &left, false)
}

/// Exit 3 "not-a-folder": nothing at `path` is a folder Wuji made, for `reason`; nothing was removed.
fn not_a_folder(path: &Path, reason: &str) -> Report {
    Report {
        verb: VERB.to_string(),
        exit: ExitCode::Refused,
        outcome: "not-a-folder".to_string(),
        lines: vec![format!("{} is not a Wuji folder: {reason}", path.display()), "nothing was removed".to_string()],
        owner: None,
        next: "repeat with the path of a request folder Wuji made".to_string(),
        fields: Vec::new(),
    }
}

/// snapshot_failure for `error`, its next attempt_head_next's when that gives one, with `target`'s try branch when it
/// is an attempt's and attempt_branch can name it. The next is read first: snapshot_failure takes the error.
fn saved_state_failure(target: &SnapshotTarget, error: SnapshotError) -> Report {
    let branch = target.attempt.and_then(|k| attempt_branch(&target.zone, &target.request, k).ok());
    let next = attempt_head_next(&error, branch.as_deref());
    let report = snapshot_failure(VERB, error);
    match next {
        Some(next) => Report { next, ..report },
        None => report,
    }
}
