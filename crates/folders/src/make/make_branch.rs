use wuji_api::{GitRefs, LogOps};
use wuji_types::{ApplyOutcome, Oid};

use super::branch_step_after::branch_step_after;
use super::{BranchStep, FolderError};
use crate::plan::branch_op;

pub(crate) fn make_branch<G: GitRefs + ?Sized, L: LogOps + ?Sized>(
    git: &G, log: &L, actor: &str, branch: &str, tip: &Oid,
) -> Result<(), FolderError> {
    let op = branch_op(log.new_op_id(), actor.to_string(), log.unix_now(), branch, tip);
    let outcome = log.apply(&op).map_err(FolderError::Oplog)?;
    let ref_now = match outcome {
        ApplyOutcome::Repeated(_) => git.read_ref(&format!("refs/heads/{branch}")).map_err(FolderError::Git)?,
        ApplyOutcome::Done(_) | ApplyOutcome::Failed(_) => None,
    };
    let exists = || FolderError::BranchExists {
        branch: branch.to_string(),
    };
    match branch_step_after(&outcome, ref_now.as_ref(), tip) {
        BranchStep::Ready => Ok(()),
        BranchStep::Exists => Err(exists()),
        BranchStep::Remake => {
            let mut again = branch_op(log.new_op_id(), actor.to_string(), log.unix_now(), branch, tip);
            again.key = format!("{}:{}", again.key, again.op_id);
            match log.apply(&again).map_err(FolderError::Oplog)? {
                ApplyOutcome::Done(_) => Ok(()),
                ApplyOutcome::Repeated(_) | ApplyOutcome::Failed(_) => Err(exists()),
            }
        }
    }
}
