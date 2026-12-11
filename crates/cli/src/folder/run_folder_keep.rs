//! run_folder_keep: `ccwuji folder keep <k>`, run in a request folder: attempt k kept, the request branch and folder
//! moved to it, every attempt folder set aside and its try branch gone, their trysnap refs kept, the set-aside folders
//! deleted once the lock is released (SPEC-cli 05).
//! No sibling test: it takes a real lock and runs git, the op log, snapshot and folders; request_folder_refusal_tests,
//! request_unsaved_tests, pending_keep_move_tests, kept_report_tests, keep_move_refused_report_tests,
//! not_removed_report_tests, with_set_aside_left_tests and set_aside_answer_tests cover its decisions. The integration
//! tests in crates/cli/tests/folder_runs/ cover it through the binary. run_folder_keep_tests.rs: keep 2 of two saved
//! attempts by a folder-keep op of the actor; keep over a folderless attempt, with no snapshot or a differing one, goes
//! ahead, any snapshot kept; an unsaved attempt, and unsaved work in the request folder, refused exit 3 with nothing
//! changed; an orphan attempt re-made and the keep of another finished in one command; a keep killed between its op and
//! the request folder's move finished by a plain repeat, outcome already-done. keep_pending_tests.rs: that kill
//! reported by status and finished first by the next save, join, absorb, undo, resolve or folder release.
//! set_aside_attempts_tests.rs: a clean keep leaves no set-aside folder, set_aside_left an empty list.
//! set_aside_keep_move_tests.rs: a request folder move refused after keep's op, exit 3 naming the keep done and the
//! files in the way; refused the same way on repeat; finished by a repeat once the staged change is cleared; a refused
//! move whose lock release also fails, exit 3 with keep's lines, the set-aside folders named and `, then ccwuji sweep`.
//! Integration tests to write (not written here): the request branch moved on after the attempts were cut, and a try
//! branch moved under the op, the cli's why and next; an orphan with no trysnap ref, exit 3 naming its folder; a file
//! the snapshot cap refuses in an attempt counts as unsaved; a join-<zone> lock held by a live pid, exit 4.

use std::path::Path;

use folders::plan::{attempt_branch, request_branch};
use folders::{keep_set_aside, move_folder_with_receipts, remake_orphans, FolderError, SetAside};
use gitio::{Git, GitError, Oid};
use oplog::LockName;
use snapshot::{folder_saved_state, snapshot_folder, SnapshotTarget};

use super::{
    attempts_saved, folder_error_report, keep_move_refused_report, kept_report, not_removed_report, pending_keep_move,
    request_folder_refusal, request_unsaved, set_aside_locked,
};
use crate::config::{snapshot_settings_for, with_receipts, Config};
use crate::context::{context_report, read_folder_context, FolderContext};
use crate::join::snapshot_failure;
use crate::opkey::op_key;
use crate::report::{failure_report, Report};
use crate::save::snapshot_target_for;
use crate::shell::ShellContext;

const VERB: &str = "folder";

/// `cwd` must be in a request folder (read_folder_context; a zone or attempt folder is request_folder_refusal's exit
/// 3). Under join-<zone> after recover (set_aside_locked), keyed by --key or op_key("folder-keep", the folder), as the
/// actor:
/// 1. with try branch k gone and the op log holding keep k's op with the request branch still at its new tip
///    (pending_keep_move), the folder's move a killed or refused keep left is finished: the folder snapshotted, then
///    moved from the op's old tip to its new one; outcome already-done (a refused move is keep_move_refused_report's,
///    as kept before). A file the snapshot's cap refused does not stop the move: move_folder_with_receipts keeps
///    untracked files that are not receipts, so such a file stays in the folder untouched (a receipt is overwritten),
///    as join's finish_pending_move does
///    (the agent verbs finish the same move through finish_pending_move, whose detector find_pending_move reads keep
///    k's op, SPEC-cli 03);
/// 2. the request folder's own work must be saved, with no file the cap refused, else exit 3 and nothing runs;
/// 3. folders' remake_orphans, before 4; 4. attempts_saved; 5. folders' keep_set_aside, its errors
///    not_removed_report's (MoveRefused exit 5); 6. the request folder moved from the request branch's old tip to the
///    kept one, saved as step 2 found it (move_folder_with_receipts' errors are keep_move_refused_report's: the
///    branch has moved, and the set-asides of step 5 are carried out of the lock with that refusal).
///
/// Both moves pass the config's receipts: an untracked receipt in the way is overwritten, anything else refuses.
///
/// set_aside_locked answers for the folders step 5 set aside (none in 1), set_aside_left a list: with the lock
/// released, finish_set_aside deletes them and with_set_aside_left adds what could not be deleted. When the release
/// fails, a done keep answers with its lines then the release's, with the release's exit and next; a refused move
/// (keep_move_refused_report) answers as itself, exit 3; either way each folder is named as left undeleted and
/// `, then ccwuji sweep` follows the next.
pub fn run_folder_keep(context: &ShellContext, config: &Config, cwd: &Path, k: u32) -> Report {
    let folder = match read_folder_context(cwd) {
        Ok(folder) => folder,
        Err(error) => return context_report(VERB, &error),
    };
    if let Some(refusal) = request_folder_refusal("folder keep <k>", &folder.record) {
        return refusal;
    }
    let Some(target) = snapshot_target_for(&folder.record, &context.actor) else {
        return failure_report(VERB, "the request folder's record names no request");
    };
    let git = Git::new(&folder.toplevel);
    let key = op_key(context.args.key.as_deref(), "folder-keep", &folder.toplevel, &[]);
    let lock = LockName::Join(target.zone.clone());
    set_aside_locked(&git, &folder.common, &lock, &key, VERB, true, || {
        keep_under_lock(&git, &folder, &target, config, k)
    })
}

fn keep_under_lock(
    git: &Git,
    folder: &FolderContext,
    target: &SnapshotTarget,
    config: &Config,
    k: u32,
) -> Result<(Report, Vec<SetAside>), Report> {
    let (zone, request, actor) = (&target.zone, &target.request, &target.actor);
    let refused = |error: FolderError| folder_error_report("keep", &error);
    let git_failed = |error: GitError| failure_report(VERB, &error.to_string());
    let settings = snapshot_settings_for(config);
    let (excludes, cap) = (&settings.excludes, settings.cap_bytes);
    let plan_refused = |error| refused(FolderError::Plan(error));
    let request_ref = format!("refs/heads/{}", request_branch(zone, request).map_err(plan_refused)?);
    let kept_branch = format!("refs/heads/{}", attempt_branch(zone, request, k).map_err(plan_refused)?);
    if git.read_ref(&kept_branch).map_err(git_failed)?.is_none() {
        let records =
            oplog::read_op_log(&folder.common).map_err(|error| failure_report(VERB, &error.to_string()))?.records;
        let branch_at = git.read_ref(&request_ref).map_err(git_failed)?;
        if let Some((old, new)) = pending_keep_move(&records, &request_ref, &kept_branch, branch_at.as_ref()) {
            // The snapshot's refused list is not a refusal here: move_folder_with_receipts keeps untracked files that
            // are not receipts, so a cap-refused file that is not a receipt stays untouched.
            snapshot_folder(&folder.toplevel, target, excludes, cap).map_err(|error| snapshot_failure(VERB, error))?;
            let report = match move_with_receipts(git, &folder.toplevel, &old, &new, actor, config) {
                Ok(_) => kept_report(k, &old, &new, &[], true),
                Err(error) => keep_move_refused_report(k, &old, &new, true, &error),
            };
            return Ok((report, Vec::new()));
        }
    }
    let state =
        folder_saved_state(&folder.toplevel, target, excludes, cap).map_err(|error| snapshot_failure(VERB, error))?;
    if !state.saved || !state.refused.is_empty() {
        return Err(request_unsaved(&folder.toplevel));
    }
    // remake_orphans first: an orphan has no branch for folder_saved_state to read until it is re-made.
    // It sets each orphan's index, re-applies its cone (which may write that attempt's files) and makes its try
    // branch; it drops nothing and a repeat finds them made. keep_set_aside then refuses an unsaved attempt before it
    // sets aside any folder or moves any branch.
    let remade = remake_orphans(git, zone, request, actor).map_err(refused)?;
    let saved = attempts_saved(git, zone, request, &settings, actor)?;
    let (old, new, set_aside) =
        keep_set_aside(git, zone, request, k, &saved, actor).map_err(|error| not_removed_report("keep", &error))?;
    let report = match move_with_receipts(git, &folder.toplevel, &old, &new, actor, config) {
        Ok(_) => kept_report(k, &old, &new, &remade, false),
        Err(error) => keep_move_refused_report(k, &old, &new, false, &error),
    };
    Ok((report, set_aside))
}

/// The request folder moved from `old` to `new`, saved, with no index tree and the config's receipts.
fn move_with_receipts(
    git: &Git,
    folder: &Path,
    old: &Oid,
    new: &Oid,
    actor: &str,
    config: &Config,
) -> Result<(), FolderError> {
    with_receipts(config, |receipts| move_folder_with_receipts(git, folder, old, new, true, actor, None, receipts.0))
}
