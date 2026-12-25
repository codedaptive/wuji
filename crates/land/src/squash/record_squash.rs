use crate::squash::{squash_applied, squash_op, NewSquash};
use wuji_api::LogOps;
use wuji_types::{HookedCommitSquashError, SquashAnswer};

pub(crate) fn record_squash<L: ?Sized + LogOps>(
    log: &L,
    kind: &str,
    new: NewSquash,
    actor: &str,
) -> Result<SquashAnswer, HookedCommitSquashError> {
    let (op_id, at) = (log.new_op_id(), log.unix_now());
    let op = squash_op(kind, &new.refname, new.prior.as_ref(), &new.squash.commit, op_id, actor, at);
    squash_applied(log.apply(&op))?;
    Ok(SquashAnswer::Made(new.squash))
}
