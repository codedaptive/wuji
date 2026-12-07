//! Drops every attempt of a request: one folder-drop-attempts op logs its intent, removes every attempt folder in
//! its step, then deletes every attempt branch (SPEC-folders WO-folders-8 "The teardown's order"). An attempt folder
//! whose branch is gone (an orphan) is OrphanAttempt, and one that cannot be reached is FolderUnreachable, before
//! anything is touched; for an orphan the next step is remake_orphans, which the caller runs first.
//! The request branch does not move; the attempts' trysnap refs stay until sweep_refs takes them when the request
//! closes.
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

use gitio::Git;
use oplog::{new_op_id, unix_now, ApplyOutcome};

use super::attempt_refs_left::attempt_refs_left;
use super::{attempt_teardowns, attempts_of, drop_op, drop_plan, orphan_attempts, Dropped};
use crate::make::{failed_op_refusal, FolderError};
use crate::plan::request_branch;
use crate::teardown::{apply_teardown, Teardown};

/// Drops every attempt of `request` in `zone` and returns the attempt numbers dropped, in k order. `saved` is the
/// caller's answer per attempt, as (k, saved): for an attempt with a folder, snapshot's folder_saved_state(..).saved
/// with no file refused. Before anything is touched: the names must make a request branch (Plan), no attempt folder may
/// have lost its branch (OrphanAttempt naming them; next step: remake_orphans, which the caller runs), every attempt,
/// with a folder or not, must be saved (AttemptsUnsaved), and every attempt folder must be reachable
/// (FolderUnreachable naming it and why; one that cannot be reached is never taken as gone). No attempts and no
/// orphan folders: Ok(empty), nothing removed and no op logged, which is also what a repeat after a completed drop
/// finds. Then, when there is a branch to delete, the folder-drop-attempts op runs (see apply_drop); with none there
/// is no attempt folder either, and no op is logged. Its intent is logged, then its step removes each attempt folder
/// in k order: the lock file is deleted and git removes the folder without force, so git itself refuses modified or
/// untracked files (Git naming the folder, that lock file written back, the op logged as failed step-refused and no
/// ref moved; folders removed before the refused one stay removed). A try branch moved between the read and the op
/// is AttemptRefsLeft, naming the attempt folders removed; every attempt branch is kept. The caller holds the lock
/// and runs oplog::recover first; drop_attempts takes no lock itself.
pub fn drop_attempts(
    git: &Git,
    zone: &str,
    request: &str,
    saved: &[(u32, bool)],
    actor: &str,
) -> Result<Vec<u32>, FolderError> {
    let rb = request_branch(zone, request).map_err(FolderError::Plan)?;
    let refs = git
        .list_refs(&format!("refs/heads/try/{zone}/{request}/"))
        .map_err(FolderError::Git)?;
    let worktrees = git.worktree_list().map_err(FolderError::Git)?;
    let attempts = attempts_of(zone, request, &refs, &worktrees);
    let orphans = orphan_attempts(zone, request, &refs, &worktrees);
    if attempts.is_empty() && orphans.is_empty() {
        return Ok(Vec::new());
    }
    let dropped = drop_plan(&attempts, &orphans, saved)?;
    let teardowns = attempt_teardowns(git, &worktrees, &dropped.remove)?;
    if let Some((first, _)) = dropped.delete.first() {
        apply_drop(git, &format!("refs/heads/{rb}"), first, &dropped, &teardowns, actor)
            .map_err(|e| attempt_refs_left(e, &dropped.remove))?;
    }
    let mut ks: Vec<u32> = attempts.iter().map(|a| a.k).collect();
    ks.sort_unstable();
    Ok(ks)
}

/// Applies drop_op through apply_teardown on the common dir, its step removing `teardowns` in order. Done is kept; the
/// step's refusal comes back as its own error (Git naming the folder). A Failed op answers the refusal its record
/// states (failed_op_refusal): RefMoved for a stale ref, StepRefused ("refused by its step: <why>") for a step
/// refusal; any other Failed record, or Repeated (which the op's unique key rules out), is RefMoved naming `first`,
/// the first branch to delete, and where it is now.
fn apply_drop(
    git: &Git,
    request_ref: &str,
    first: &str,
    dropped: &Dropped,
    teardowns: &[Teardown],
    actor: &str,
) -> Result<(), FolderError> {
    let common = git.common_dir().map_err(FolderError::Git)?;
    let op = drop_op(new_op_id(), actor.to_string(), unix_now(), request_ref, dropped).map_err(FolderError::Git)?;
    let failed = match apply_teardown(git, &common, &op, &[], teardowns)? {
        ApplyOutcome::Done(_) => return Ok(()),
        ApplyOutcome::Failed(record) => Some(record),
        ApplyOutcome::Repeated(_) => None,
    };
    if let Some(err) = failed.as_ref().and_then(failed_op_refusal) {
        return Err(err);
    }
    Err(FolderError::RefMoved {
        refname: first.to_string(),
        at: git.read_ref(first).map_err(FolderError::Git)?,
    })
}
