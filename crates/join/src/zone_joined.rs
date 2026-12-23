use wuji_api::LogOps;
use crate::base_values::base_values;
use crate::op_applied::op_applied;
use crate::zone_request_op::zone_request_op;
use crate::{BaseJoinAnswer, JoinRunError, RequestBase};
use wuji_types::{Oid, ProtectedRef};

#[allow(clippy::too_many_arguments)]
pub(crate) fn zone_joined<L: ?Sized + LogOps>(
    log: &L,
    zone_ref: String,
    zone_tip: Oid,
    request_ref: &str,
    from: Oid,
    to: Oid,
    before: &RequestBase,
    actor: &str,
) -> Result<BaseJoinAnswer, JoinRunError> {
    let op = zone_request_op(&zone_ref, &zone_tip, request_ref, &from, &to, log.new_op_id(), actor, log.unix_now());
    let values = base_values(before, &RequestBase { base: zone_tip.clone(), partners: vec![] });
    op_applied(
        log.apply_protected_with_values(
            &op,
            &[ProtectedRef { refname: zone_ref.clone(), by: "join".to_string() }],
            &values,
        )
        .map(|valued| valued.outcome),
    )?;
    Ok(BaseJoinAnswer::ZoneJoined {
        zone_ref,
        request_ref: request_ref.to_string(),
        from: zone_tip,
        request_from: from,
        to,
    })
}
