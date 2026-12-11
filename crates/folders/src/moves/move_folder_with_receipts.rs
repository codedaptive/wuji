//! Moves a folder from one tip to another: its files and index by gitio, inside the folder-move op that moves its
//! branch when the branch is still at the old tip. No unit test for the git and op-log path: it runs git and appends
//! to the op log. move_folder_with_receipts_tests covers the unsaved refusal, move_attempts_tests the tries made at the
//! files-and-index move, branch_move_for_tests where the branch stands against the two tips, moved_or_refused_tests a
//! gitio refusal, and move_op_tests the op as data. The ZITs in crates/folders/tests/folders/ cover it in a throwaway
//! repository: moves.rs (a moved folder over unsaved work is refused; after join's rebase the files and index move
//! with no op logged; with the branch at the old tip one folder-move op moves files and branch; a local change in the
//! way logs one failed step-refused op with the files and branch unmoved; a run killed inside the step leaves the
//! intent open for recover, and the repeat moves the branch), move_receipts.rs (a receipt in the way is overwritten, a
//! non-receipt refused, a receipt beside a non-receipt deleted while the non-receipt is refused, and a receipt outside
//! the folder's sparse paths is deleted and not written),
//! index_tree_moves.rs (the index-tree cases, a receipt among them) and move_held_oplog.rs (a held `oplog` refuses
//! before any file moves).

use std::path::Path;

use gitio::{FolderMoveOutcome, Git, Oid};
use oplog::{apply_protected_with_step, new_op_id, unix_now, ApplyOutcome, Op};

use super::branch_move_for::branch_move_for;
use super::move_attempts::move_attempts;
use super::moved_or_refused::moved_or_refused;
use super::{move_op, BranchMove};
use crate::make::FolderError;
use crate::teardown::step_why;

/// Moves `folder` from tip `old` to tip `new`. `saved` is the caller's answer to whether the folder's work is saved;
/// false is NotSaved before any git run. A detached HEAD is NotAFolder; a branch at neither tip is BranchElsewhere,
/// before anything changes. The files and index move by the tries of move_attempts: without `index_tree`, the plain
/// move from `old`; with `index_tree` t, the plain move first and, only if git refuses it, the index set to t and a
/// move from t. Every try passes `receipts` to gitio's folder_move_with_receipts unchanged: an untracked file in the
/// way whose path, from the top of the working copy, `receipts` matches is deleted, and `new`'s version is written
/// where the folder's sparse paths hold the path and left out where they do not; any other untracked file in the way
/// that is not ignored still refuses the try. git refusing every try is MoveRefused naming the last refusal's paths:
/// the receipts deleted before the refusal stay deleted, the only change it leaves to the files; the branch is not
/// moved and, with t, the index is left at t. A branch already at `new` (join moved it with its own op) has its files
/// moved with no op and no lock. A branch at `old` has its files moved as the step of one folder-move op, under `oplog`
/// from the repeat check through the closing record: a held `oplog` is Oplog before any file moves, and a refused move
/// also logs that op failed as step-refused. A kill inside the step leaves the intent open for oplog::recover to close,
/// and a repeat runs the same move again: Ok if git allows it, else MoveRefused (an untracked file at a path the old
/// tree held is in the way; a receipt deleted before the kill no longer is). The caller holds the folder's lock and
/// runs oplog::recover first.
#[allow(clippy::too_many_arguments)]
pub fn move_folder_with_receipts(
    git: &Git,
    folder: &Path,
    old: &Oid,
    new: &Oid,
    saved: bool,
    actor: &str,
    index_tree: Option<&Oid>,
    receipts: &dyn Fn(&Path) -> bool,
) -> Result<(), FolderError> {
    if !saved {
        return Err(FolderError::NotSaved { path: folder.to_path_buf() });
    }
    let (branch, commit) = git.head(folder).map_err(FolderError::Git)?;
    let Some(branch) = branch else {
        return Err(FolderError::NotAFolder {
            path: folder.to_path_buf(),
            reason: "its HEAD names no branch".to_string(),
        });
    };
    let step = branch_move_for(commit.as_ref(), old, new);
    if step == BranchMove::Elsewhere {
        return Err(FolderError::BranchElsewhere { branch, at: commit, old: old.clone(), new: new.clone() });
    }
    let files = || move_files(git, folder, old, new, index_tree, receipts);
    match step {
        BranchMove::Move => move_branch(git, &branch, old, new, actor, files),
        BranchMove::AlreadyMoved | BranchMove::Elsewhere => files(),
    }
}

/// Runs each try of move_attempts until one moves; the last outcome is the answer. move_attempts always gives at
/// least one try, so the starting Moved is always replaced.
fn move_files(
    git: &Git,
    folder: &Path,
    old: &Oid,
    new: &Oid,
    index_tree: Option<&Oid>,
    receipts: &dyn Fn(&Path) -> bool,
) -> Result<(), FolderError> {
    let mut outcome = FolderMoveOutcome::Moved;
    for attempt in move_attempts(old, index_tree) {
        if let Some(tree) = attempt.set_index {
            git.set_index(folder, tree).map_err(FolderError::Git)?;
        }
        outcome = git.folder_move_with_receipts(folder, attempt.from, new, receipts).map_err(FolderError::Git)?;
        if outcome == FolderMoveOutcome::Moved {
            break;
        }
    }
    moved_or_refused(folder, outcome)
}

/// Applies the folder-move op with `files` as its step. Repeated means that exact move was logged before and the
/// branch is back at `old`, so the op is applied again under a key ending in its own op id, as make_branch does;
/// anything but Done, either time, is BranchElsewhere naming where the branch is now.
fn move_branch(
    git: &Git,
    branch: &str,
    old: &Oid,
    new: &Oid,
    actor: &str,
    files: impl Fn() -> Result<(), FolderError>,
) -> Result<(), FolderError> {
    let common = git.common_dir().map_err(FolderError::Git)?;
    let op = move_op(new_op_id(), actor.to_string(), unix_now(), branch, old, new);
    match apply_with_files(git, &common, &op, &files)? {
        ApplyOutcome::Done(_) => return Ok(()),
        ApplyOutcome::Repeated(_) => {
            let mut again = move_op(new_op_id(), actor.to_string(), unix_now(), branch, old, new);
            again.key = format!("{}:{}", again.key, again.op_id);
            if let ApplyOutcome::Done(_) = apply_with_files(git, &common, &again, &files)? {
                return Ok(());
            }
        }
        ApplyOutcome::Failed(_) => {}
    }
    Err(FolderError::BranchElsewhere {
        branch: branch.to_string(),
        at: git.read_ref(branch).map_err(FolderError::Git)?,
        old: old.clone(),
        new: new.clone(),
    })
}

/// Runs `op` through oplog's step form with no protected refs and no values, `files` its step. The step keeps its
/// FolderError and gives the op log step_why's OplogError for the record's why, since apply_protected_with_step
/// returns the step's error and its own through one Err; any other op log refusal is Oplog.
fn apply_with_files(
    git: &Git,
    common: &Path,
    op: &Op,
    files: &impl Fn() -> Result<(), FolderError>,
) -> Result<ApplyOutcome, FolderError> {
    let mut refused: Option<FolderError> = None;
    match apply_protected_with_step(git, common, op, &[], &[], || {
        files().map_err(|e| {
            let why = step_why(&e);
            refused = Some(e);
            why
        })
    }) {
        Ok(valued) => Ok(valued.outcome),
        Err(e) => Err(refused.take().unwrap_or(FolderError::Oplog(e))),
    }
}
