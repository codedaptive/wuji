//! drop_with: the body of drop_attempts and drop_attempts_set_aside (SPEC-folders WO-folders-8 "The teardown's
//! order", "Set aside").
//! No unit test: it runs git and appends to the op log. request_branch_tests, unsaved_attempts_tests,
//! drop_op_tests, failed_op_refusal_tests, attempt_refs_left_tests, drop_plan_tests, attempts_of_tests and
//! orphan_attempts_tests cover its decisions. A kill inside the op leaves the remaining folders and every branch; a
//! repeat given the same saved list finds them and finishes.
//! tests/folders/attempts_drop.rs covers, in a throwaway repository: a drop of 3 saved attempts removes all three
//! folders and branches in one folder-drop-attempts op, with the request branch unmoved and the trysnap refs left; an
//! unsaved attempt (with a folder, or a folderless branch) is AttemptsUnsaved, with nothing changed; an untracked file
//! in an attempt folder is git's refusal, with the op logged as failed (refused by its step) and no ref moved, and a
//! repeat after cleaning it finishes; a repeat after a completed drop returns empty and logs nothing; a try branch
//! moved between the read and the op is AttemptRefsLeft, with the branches kept and the folders already removed, and
//! a repeat given the same saved list finishes; an attempt folder whose try branch was deleted is OrphanAttempt
//! naming its folder, with nothing touched, and after remake_orphans a drop with every attempt saved finishes and
//! remove of the request folder goes ahead. tests/folders/attempts_remove.rs covers remove of the request folder
//! going ahead after drop_attempts.
//! tests/folders/set_aside.rs covers drop_attempts_set_aside setting each attempt folder aside until
//! finish_set_aside.

use gitio::Git;
use oplog::{new_op_id, unix_now, ApplyOutcome};

use super::attempt_refs_left::attempt_refs_left;
use super::{attempt_teardowns, attempts_of, drop_op, drop_plan, orphan_attempts, Dropped};
use crate::make::{failed_op_refusal, FolderError};
use crate::plan::request_branch;
use crate::teardown::{apply_teardown_set_aside, name_set_aside, SetAside, Teardown};

/// drop_attempts' contract, its answer with the folders set aside: with `set_aside`, the attempt folders' teardowns
/// are named (name_set_aside), so each present one is set aside in the op's step rather than deleted under the lock,
/// and the caller deletes their files with finish_set_aside once it holds no lock. Without it, with no op run, or on a
/// refusal, none.
pub(crate) fn drop_with(
    git: &Git,
    zone: &str,
    request: &str,
    saved: &[(u32, bool)],
    actor: &str,
    set_aside: bool,
) -> Result<(Vec<u32>, Vec<SetAside>), FolderError> {
    let rb = request_branch(zone, request).map_err(FolderError::Plan)?;
    let refs = git
        .list_refs(&format!("refs/heads/try/{zone}/{request}/"))
        .map_err(FolderError::Git)?;
    let worktrees = git.worktree_list().map_err(FolderError::Git)?;
    let attempts = attempts_of(zone, request, &refs, &worktrees);
    let orphans = orphan_attempts(zone, request, &refs, &worktrees);
    if attempts.is_empty() && orphans.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }
    let dropped = drop_plan(&attempts, &orphans, saved)?;
    let mut teardowns = attempt_teardowns(git, &worktrees, &dropped.remove)?;
    if set_aside {
        teardowns = name_set_aside(teardowns);
    }
    let aside = match dropped.delete.first() {
        Some((first, _)) => apply_drop(git, &format!("refs/heads/{rb}"), first, &dropped, &teardowns, actor)
            .map_err(|e| attempt_refs_left(e, &dropped.remove))?,
        None => Vec::new(),
    };
    let mut ks: Vec<u32> = attempts.iter().map(|a| a.k).collect();
    ks.sort_unstable();
    Ok((ks, aside))
}

/// Applies drop_op through apply_teardown_set_aside on the common dir, its step removing `teardowns` in order. Done is
/// kept, answering the folders set aside; the step's refusal comes back as its own error (Git naming the folder). A
/// Failed op answers the refusal its record states (failed_op_refusal): RefMoved for a stale ref, StepRefused ("refused by its step: <why>") for a step
/// refusal; any other Failed record, or Repeated (which the op's unique key rules out), is RefMoved naming `first`,
/// the first branch to delete, and where it is now.
fn apply_drop(
    git: &Git,
    request_ref: &str,
    first: &str,
    dropped: &Dropped,
    teardowns: &[Teardown],
    actor: &str,
) -> Result<Vec<SetAside>, FolderError> {
    let common = git.common_dir().map_err(FolderError::Git)?;
    let op = drop_op(new_op_id(), actor.to_string(), unix_now(), request_ref, dropped).map_err(FolderError::Git)?;
    let failed = match apply_teardown_set_aside(git, &common, &op, &[], teardowns)? {
        (ApplyOutcome::Done(_), aside) => return Ok(aside),
        (ApplyOutcome::Failed(record), _) => Some(record),
        (ApplyOutcome::Repeated(_), _) => None,
    };
    if let Some(err) = failed.as_ref().and_then(failed_op_refusal) {
        return Err(err);
    }
    Err(FolderError::RefMoved {
        refname: first.to_string(),
        at: git.read_ref(first).map_err(FolderError::Git)?,
    })
}
