use wuji_api::{check_restore_ref_names, read_ref_value, OplogStore};
use super::local_records_in;
use wuji_types::OpCaller;
use wuji_types::{
    caller_op, find_done_in, plan_restore, refuse_evidence_moves, ApplyOutcome, OplogError, ProtectedRef,
};
use crate::apply::new_op_id_in;
use crate::protect::apply_protected_in;
use crate::store::unix_seconds;

pub fn restore_in<G: ?Sized + wuji_api::GitRefs + wuji_api::GitHistory>(
    git: &G,
    store: OplogStore<'_>,
    op_id: &str,
    refs: &[String],
    caller: &OpCaller,
    protected: &[ProtectedRef],
) -> Result<ApplyOutcome, OplogError> {
    let records = local_records_in(store)?;
    if let Some(done) = find_done_in(&records, &caller.key, |r| r) {
        return Ok(ApplyOutcome::Repeated(done.clone()));
    }
    check_restore_ref_names(git, refs)?;
    let current = refs
        .iter()
        .map(|r| Ok((r.clone(), read_ref_value(git, r)?)))
        .collect::<Result<Vec<_>, OplogError>>()?;
    let moves = plan_restore(&records, op_id, &current)?;
    refuse_evidence_moves(&moves)?;
    let op = caller_op(caller, "restore", new_op_id_in(store), unix_seconds(store), moves);
    apply_protected_in(git, store, &op, protected)
}
