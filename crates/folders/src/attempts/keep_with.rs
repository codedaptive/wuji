use std::time::Duration;

use gitio::{Git, Oid};
use oplog::{new_op_id, unix_now, ApplyOutcome, Op, PidProbe};

use super::attempt_refs_left::attempt_refs_left;
use super::{attempt_teardowns, attempts_of, keep_op, keep_plan, orphan_attempts, request_held, Kept};
use crate::make::{failed_op_refusal, FolderError};
use crate::plan::{attempt_branch, request_branch};
use crate::teardown::{apply_teardown_set_aside, name_set_aside, SetAside, Teardown};

#[allow(clippy::too_many_arguments)]
pub(crate) fn keep_with(
    git: &Git,
    zone: &str,
    request: &str,
    k: u32,
    saved: &[(u32, bool)],
    actor: &str,
    pids: &dyn PidProbe,
    folders_wait: Duration,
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
    let teardowns = name_set_aside(attempt_teardowns(git, &worktrees, &kept.remove)?);
    let aside = apply_keep(git, &request_ref, &request_tip, &kept, &teardowns, actor, pids, folders_wait)
        .map_err(|e| attempt_refs_left(e, &kept.remove))?;
    Ok((request_tip, kept.tip, aside))
}

#[allow(clippy::too_many_arguments)]
fn apply_keep(
    git: &Git,
    request_ref: &str,
    request_tip: &Oid,
    kept: &Kept,
    teardowns: &[Teardown],
    actor: &str,
    pids: &dyn PidProbe,
    folders_wait: Duration,
) -> Result<Vec<SetAside>, FolderError> {
    let common = git.common_dir().map_err(FolderError::Git)?;
    let op = || -> Result<Op, FolderError> {
        keep_op(new_op_id(), actor.to_string(), unix_now(), request_ref, request_tip, kept).map_err(FolderError::Git)
    };
    let failed = match apply_teardown_set_aside(git, &common, &op()?, &[], teardowns, pids, folders_wait)? {
        (ApplyOutcome::Done(_), aside) => return Ok(aside),
        (ApplyOutcome::Failed(record), _) => Some(record),
        (ApplyOutcome::Repeated(_), _) => {
            let mut again = op()?;
            again.key = format!("{}:{}", again.key, again.op_id);
            match apply_teardown_set_aside(git, &common, &again, &[], teardowns, pids, folders_wait)? {
                (ApplyOutcome::Done(_), aside) => return Ok(aside),
                (ApplyOutcome::Failed(record), _) => Some(record),
                (ApplyOutcome::Repeated(_), _) => None,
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
