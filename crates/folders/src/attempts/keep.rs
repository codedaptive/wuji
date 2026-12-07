//! Keeps one attempt: one folder-keep op logs its intent, removes every attempt folder in its step, then moves the
//! request branch to the kept attempt's tip and deletes every attempt branch (SPEC-folders WO-folders-8 "The
//! teardown's order"). Before anything is touched, attempt k's folder with its branch gone is AttemptMissing, any
//! other attempt folder whose branch is gone (an orphan) is OrphanAttempt (next step: remake_orphans, which the
//! caller runs first), and an attempt folder that cannot be reached is FolderUnreachable.
//! No unit test: it runs git and appends to the op log. request_branch_tests, attempt_branch_tests,
//! request_held_tests, keep_op_tests, failed_op_refusal_tests, attempt_refs_left_tests, keep_plan_tests,
//! attempts_of_tests and orphan_attempts_tests cover its decisions.
//! A kill inside the op leaves the remaining folders and every branch; a repeat given the same saved list finds them
//! and finishes. tests/folders/attempts_keep.rs covers, in a throwaway repository: keep(2) of 3 with every dropped
//! attempt saved leaves the request branch at try-2's tip, all three try folders and branches gone, and one
//! folder-keep op logged; an unsaved dropped attempt is AttemptsUnsaved, with nothing changed; a request branch moved
//! on (a commit on it after the attempts were cut) is RequestMovedOn, with nothing changed; an untracked file in an
//! attempt folder is git's refusal, with the op logged as failed (refused by its step) and no ref moved, and a repeat
//! after cleaning it finishes; a repeat after a completed keep is AttemptMissing; the attempts' trysnap refs are left
//! in place; an attempt folder whose try branch was deleted is OrphanAttempt naming its folder, with nothing touched,
//! and keep of that k is AttemptMissing; after remake_orphans, keep of another attempt with the re-made one saved
//! finishes; a try branch moved between the read and the op is AttemptRefsLeft, with every branch kept and the
//! folders already removed, and a repeat given the same saved list finishes; the request branch moved there is
//! AttemptRefsLeft likewise, and a repeat refuses afresh as RequestMovedOn. tests/folders/attempts_remove.rs and
//! attempts_keep.rs cover remove of the request folder going ahead after keep, and after remake_orphans and keep.
//! tests/folders/attempts_remake.rs covers keep of a re-made attempt.

use gitio::{Git, Oid};
use oplog::{new_op_id, unix_now, ApplyOutcome, Op};

use super::attempt_refs_left::attempt_refs_left;
use super::{attempt_teardowns, attempts_of, keep_op, keep_plan, orphan_attempts, request_held, Kept};
use crate::make::{failed_op_refusal, FolderError};
use crate::plan::{attempt_branch, request_branch};
use crate::teardown::{apply_teardown, Teardown};

/// Keeps attempt `k` of `request` in `zone` and returns (the request branch's tip before, the kept tip), so the caller
/// can move the request folder with move_folder(old, new). `saved` is the caller's answer per attempt to be dropped, as
/// (k, saved): for an attempt with a folder, snapshot's folder_saved_state(..).saved with no file refused. Before
/// anything is touched: the request branch must exist (RequestBranchMissing), attempt k must exist (AttemptMissing,
/// which is also the answer for an orphan k, as it has no branch), no attempt folder may have lost its branch
/// (OrphanAttempt naming them; next step: remake_orphans, which the caller runs), every other attempt, with a folder or
/// not, must be saved (AttemptsUnsaved), the kept tip must descend from the request tip (RequestMovedOn), and every
/// attempt folder must be reachable (FolderUnreachable naming it and why; one that cannot be reached is never taken
/// as gone). Then the folder-keep op runs; see apply_keep. Its intent is logged, then its step removes each attempt
/// folder, the kept attempt's last: the lock file is deleted and git removes the folder without force, so git itself
/// refuses modified or untracked files (Git naming the folder, that lock file written back, the op logged as failed
/// step-refused and no ref moved; folders removed before the refused one stay removed). A try branch or the request
/// branch moved between the read and the op is AttemptRefsLeft, naming the attempt folders removed; every branch is
/// kept. The caller holds the lock and runs oplog::recover first; keep takes no lock itself. After a completed keep
/// no attempt branch is left, so a repeat is AttemptMissing.
pub fn keep(
    git: &Git,
    zone: &str,
    request: &str,
    k: u32,
    saved: &[(u32, bool)],
    actor: &str,
) -> Result<(Oid, Oid), FolderError> {
    let rb = request_branch(zone, request).map_err(FolderError::Plan)?;
    let ab = attempt_branch(zone, request, k).map_err(FolderError::Plan)?;
    let request_ref = format!("refs/heads/{rb}");
    let request_tip = git
        .read_ref(&request_ref)
        .map_err(FolderError::Git)?
        .ok_or_else(|| FolderError::RequestBranchMissing { branch: rb.clone() })?;
    let refs = git
        .list_refs(&format!("refs/heads/try/{zone}/{request}/"))
        .map_err(FolderError::Git)?;
    let worktrees = git.worktree_list().map_err(FolderError::Git)?;
    let kept = keep_plan(
        &ab,
        k,
        &attempts_of(zone, request, &refs, &worktrees),
        &orphan_attempts(zone, request, &refs, &worktrees),
        saved,
    )?;
    let merge_base = git.merge_base(&request_tip, &kept.tip).map_err(FolderError::Git)?;
    if !request_held(&request_tip, merge_base.as_ref()) {
        return Err(FolderError::RequestMovedOn { branch: rb, attempt: ab });
    }
    let teardowns = attempt_teardowns(git, &worktrees, &kept.remove)?;
    apply_keep(git, &request_ref, &request_tip, &kept, &teardowns, actor)
        .map_err(|e| attempt_refs_left(e, &kept.remove))?;
    Ok((request_tip, kept.tip))
}

/// Applies keep_op through apply_teardown on the common dir, its step removing `teardowns` in order. Done is kept; the
/// step's refusal comes back as its own error (Git naming the folder). Repeated means that exact keep was logged
/// before, yet keep_plan found the attempt branches again, so it applies once more with an op whose key ends in its
/// own op id, as make_branch and delete_folder_refs do, which runs the step. A Failed op answers the refusal its
/// record states (failed_op_refusal): RefMoved for a stale ref, StepRefused ("refused by its step: <why>") for a step
/// refusal; any other Failed record, or a second op answered Repeated, is RefMoved naming the request ref and where it
/// is now.
fn apply_keep(
    git: &Git,
    request_ref: &str,
    request_tip: &Oid,
    kept: &Kept,
    teardowns: &[Teardown],
    actor: &str,
) -> Result<(), FolderError> {
    let common = git.common_dir().map_err(FolderError::Git)?;
    let op = || -> Result<Op, FolderError> {
        keep_op(new_op_id(), actor.to_string(), unix_now(), request_ref, request_tip, kept).map_err(FolderError::Git)
    };
    let failed = match apply_teardown(git, &common, &op()?, &[], teardowns)? {
        ApplyOutcome::Done(_) => return Ok(()),
        ApplyOutcome::Failed(record) => Some(record),
        ApplyOutcome::Repeated(_) => {
            let mut again = op()?;
            again.key = format!("{}:{}", again.key, again.op_id);
            match apply_teardown(git, &common, &again, &[], teardowns)? {
                ApplyOutcome::Done(_) => return Ok(()),
                ApplyOutcome::Failed(record) => Some(record),
                ApplyOutcome::Repeated(_) => None,
            }
        }
    };
    if let Some(err) = failed.as_ref().and_then(failed_op_refusal) {
        return Err(err);
    }
    Err(FolderError::RefMoved {
        refname: request_ref.to_string(),
        at: git.read_ref(request_ref).map_err(FolderError::Git)?,
    })
}
