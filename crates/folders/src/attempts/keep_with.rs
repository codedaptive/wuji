use wuji_api::{FileSystem, GitFolder, GitHistory, GitRefs, GitRepo, LogOps};
use wuji_types::{ApplyOutcome, Oid, Op};

use super::attempt_refs_left::attempt_refs_left;
use super::{attempt_teardowns, attempts_of, keep_op, keep_plan, orphan_attempts, request_held, Kept};
use crate::make::{failed_op_refusal, FolderError};
use crate::plan::{attempt_branch, request_branch};
use crate::teardown::{FolderLocks, apply_teardown_set_aside, name_set_aside, SetAside, Teardown};

#[allow(clippy::too_many_arguments)]
pub(crate) fn keep_with<G: GitRepo + GitRefs + GitHistory + GitFolder + ?Sized, L: LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    zone: &str,
    request: &str,
    k: u32,
    saved: &[(u32, bool)],
    actor: &str,
    locks: FolderLocks<'_>,
) -> Result<(Oid, Oid, Vec<SetAside>), FolderError> {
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
    let teardowns = name_set_aside(log, attempt_teardowns(git, fs, &worktrees, &kept.remove)?);
    let aside = apply_keep(git, log, fs, &request_ref, &request_tip, &kept, &teardowns, actor, locks)
        .map_err(|e| attempt_refs_left(e, &kept.remove))?;
    Ok((request_tip, kept.tip, aside))
}

#[allow(clippy::too_many_arguments)]
fn apply_keep<G: GitRepo + GitRefs + GitHistory + GitFolder + ?Sized, L: LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    request_ref: &str,
    request_tip: &Oid,
    kept: &Kept,
    teardowns: &[Teardown],
    actor: &str,
    locks: FolderLocks<'_>,
) -> Result<Vec<SetAside>, FolderError> {
    let common = git.common_dir().map_err(FolderError::Git)?;
    let op = || -> Result<Op, FolderError> {
        keep_op(log.new_op_id(), actor.to_string(), log.unix_now(), request_ref, request_tip, kept).map_err(FolderError::Git)
    };
    let (valued, aside) = apply_teardown_set_aside(git, log, fs, &common, &op()?, &[], teardowns, &[], locks.wait)?;
    let failed = match valued.outcome {
        ApplyOutcome::Done(_) => return Ok(aside),
        ApplyOutcome::Failed(record) => Some(record),
        ApplyOutcome::Repeated(_) => {
            let mut again = op()?;
            again.key = format!("{}:{}", again.key, again.op_id);
            let (valued, aside) = apply_teardown_set_aside(git, log, fs, &common, &again, &[], teardowns, &[], locks.wait)?;
            match valued.outcome {
                ApplyOutcome::Done(_) => return Ok(aside),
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
