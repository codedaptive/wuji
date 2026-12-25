use wuji_api::LogOps;
use crate::base_values::base_values;
use crate::op_applied::op_applied;
use crate::rebase_op::rebase_op;
use crate::{BaseJoinAnswer, RequestBase};
use wuji_types::{JoinRunError, Oid};

pub(crate) fn rebased<L: ?Sized + LogOps>(
    log: &L,
    request_ref: &str,
    from: Oid,
    to: Oid,
    before: &RequestBase,
    new: RequestBase,
    actor: &str,
) -> Result<BaseJoinAnswer, JoinRunError> {
    let op = rebase_op(request_ref, &from, &to, &new.base, log.new_op_id(), actor, log.unix_now());
    op_applied(log.apply_with_values(&op, &base_values(before, &new)).map(|valued| valued.outcome))?;
    Ok(BaseJoinAnswer::Rebased { request_ref: request_ref.to_string(), from, to, base: new })
}
