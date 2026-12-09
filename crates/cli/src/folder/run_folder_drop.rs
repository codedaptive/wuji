//! run_folder_drop: `ccwuji folder drop`, run in a request folder: every attempt of the request dropped, their folders
//! set aside and their try branches gone, the request branch unmoved and the trysnap refs kept, the set-aside folders
//! deleted once the lock is released (SPEC-cli 05).
//! No sibling test: it takes a real lock and runs git, the op log, snapshot and folders; request_folder_refusal_tests,
//! attempt_saved_tests, dropped_report_tests, not_removed_report_tests and with_set_aside_left_tests cover its
//! decisions. The integration tests in crates/cli/tests/folder_runs/ cover it through the binary.
//! run_folder_drop_tests.rs: saved attempts dropped by an op of the actor with the request unmoved and their snapshots
//! kept; a branch-only attempt whose trysnap tree equals its tip's tree dropped; one with no trysnap ref refused exit
//! 3 naming its branch, nothing changed. set_aside_attempts_tests.rs: a clean drop leaves no set-aside folder,
//! set_aside_left an empty list; a failed deletion is exit 0 with the set_aside_left line and list, next ccwuji sweep.
//! set_aside_refusal_tests.rs: a change only git's status sees in an attempt refused exit 5 naming its folder.
//! Integration tests to write (not written here): a try branch moved under the op, the cli's why and
//! next; an orphan attempt folder with no trysnap ref, exit 3 naming the folder; a join-<zone> lock held by a live pid,
//! exit 4.

use std::path::Path;

use folders::{drop_attempts_set_aside, finish_set_aside, remake_orphans, FolderError};
use gitio::Git;
use oplog::{KillPidProbe, LockName};

use super::{
    attempts_saved, dropped_report, folder_error_report, not_removed_report, request_folder_refusal, with_set_aside_left,
};
use crate::config::{snapshot_settings_for, Config};
use crate::context::{context_report, read_folder_context};
use crate::lock::locked_act;
use crate::opkey::op_key;
use crate::report::{failure_report, Report};
use crate::shell::ShellContext;

const VERB: &str = "folder";

/// `cwd` must be in a request folder (read_folder_context; a zone or attempt folder is request_folder_refusal's exit
/// 3). Under join-<zone> after recover (locked_act), keyed by --key or op_key("folder-drop", the folder), as the actor:
/// folders' remake_orphans, then attempts_saved, then folders' drop_attempts_set_aside, in that order, its errors
/// not_removed_report's (MoveRefused exit 5). With the lock released, finish_set_aside deletes the folders it set
/// aside, and with_set_aside_left adds what could not be deleted (set_aside_left a list).
pub fn run_folder_drop(context: &ShellContext, config: &Config, cwd: &Path) -> Report {
    let folder = match read_folder_context(cwd) {
        Ok(folder) => folder,
        Err(error) => return context_report(VERB, &error),
    };
    if let Some(refusal) = request_folder_refusal("folder drop", &folder.record) {
        return refusal;
    }
    let Some(request) = folder.record.request.as_deref() else {
        return failure_report(VERB, "the request folder's record names no request");
    };
    let (zone, actor) = (&folder.record.zone, &context.actor);
    let git = Git::new(&folder.toplevel);
    let settings = snapshot_settings_for(config);
    let key = op_key(context.args.key.as_deref(), "folder-drop", &folder.toplevel, &[]);
    let lock = LockName::Join(zone.clone());
    let done = locked_act(&git, &folder.common, &lock, &key, &KillPidProbe, VERB, || {
        let refused = |error: FolderError| folder_error_report("drop", &error);
        // remake_orphans first: an orphan has no branch for folder_saved_state to read until it is re-made.
        // It sets each orphan's index, re-applies its cone (which may write that attempt's files) and makes its try
        // branch; it drops nothing and a repeat finds them made. drop_attempts_set_aside then refuses an unsaved
        // attempt before it sets aside any folder or removes any branch.
        let remade = remake_orphans(&git, zone, request, actor).map_err(refused)?;
        let saved = attempts_saved(&git, zone, request, &settings, actor)?;
        let (dropped, set_aside) = drop_attempts_set_aside(&git, zone, request, &saved, actor)
            .map_err(|error| not_removed_report("drop", &error))?;
        Ok((dropped_report(&dropped, &remade), set_aside))
    });
    let (report, set_aside) = match done {
        Ok(done) => done,
        Err(report) => return report,
    };
    with_set_aside_left(report, &finish_set_aside(&set_aside), true)
}
