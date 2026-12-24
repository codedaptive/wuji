use crate::landing::{read_landing_state, resolve_landing_state};
use crate::squash::{read_prior_squash, read_tip, LandRefs};
use crate::withdraw::{decide_withdraw, withdraw_op, WithdrawAnswer, WithdrawError};
use wuji_api::{FileSystem, GitHistory, GitObjects, GitRefs, GitRepo, LogOps};
use wuji_types::{ApplyOutcome, OplogError};

pub(crate) fn withdraw_ref<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    refs: &LandRefs,
    zone: &str,
    refname: &str,
    actor: &str,
) -> Result<WithdrawAnswer, WithdrawError> {
    let origin = read_tip(git, &format!("refs/heads/{}", refs.origin_branch)).map_err(WithdrawError::Squash)?;
    let Some(prior) = read_prior_squash(git, refname, &origin).map_err(WithdrawError::Squash)? else {
        return Ok(WithdrawAnswer::Absent);
    };
    let common = git.common_dir().map_err(WithdrawError::Git)?;
    let state = match read_landing_state(fs, &common).map_err(WithdrawError::State)? {
        Some(state) => {
            let integration = read_tip(git, &format!("refs/heads/{}", refs.integration_branch))
                .map_err(WithdrawError::Squash)?;
            Some(resolve_landing_state(state, &integration))
        }
        None => None,
    };
    decide_withdraw(zone, &prior.commit, &origin, prior.in_origin, state.as_ref())?;
    let op = withdraw_op(refname, &prior.commit, log.new_op_id(), actor, log.unix_now()).map_err(WithdrawError::Git)?;
    withdraw_applied(log.apply(&op))?;
    Ok(WithdrawAnswer::Withdrawn { commit: prior.commit, change_id: prior.change_id })
}

fn withdraw_applied(outcome: Result<ApplyOutcome, OplogError>) -> Result<(), WithdrawError> {
    match outcome.map_err(WithdrawError::Oplog)? {
        ApplyOutcome::Done(_) => Ok(()),
        ApplyOutcome::Repeated(record) => Err(WithdrawError::OpRepeated(record)),
        ApplyOutcome::Failed(record) => Err(WithdrawError::OpFailed(record)),
    }
}
