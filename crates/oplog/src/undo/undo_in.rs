use wuji_api::{read_ref_value, OplogStore};
use super::local_records_in;
use wuji_types::OpCaller;
use wuji_types::{
    caller_op, find_done_in, find_undo_target, plan_undo, refuse_evidence_moves, ApplyOutcome, OplogError,
    ProtectedRef,
};
use crate::apply::new_op_id_in;
use crate::protect::apply_protected_in;
use crate::store::unix_seconds;

pub fn undo_in<G: ?Sized + wuji_api::GitRefs + wuji_api::GitHistory>(
    git: &G,
    store: OplogStore<'_>,
    scope: &[String],
    caller: &OpCaller,
    protected: &[ProtectedRef],
) -> Result<ApplyOutcome, OplogError> {
    let records = local_records_in(store)?;
    if let Some(done) = find_done_in(&records, &caller.key, |r| r) {
        return Ok(ApplyOutcome::Repeated(done.clone()));
    }
    let target = find_undo_target(&records, scope)
        .ok_or_else(|| OplogError::NothingToUndo { refs: scope.to_vec() })?;
    let current = records[target]
        .moves
        .iter()
        .map(|m| Ok((m.refname.clone(), read_ref_value(git, &m.refname)?)))
        .collect::<Result<Vec<_>, OplogError>>()?;
    let moves = plan_undo(&records, target, &current)?;
    refuse_evidence_moves(&moves)?;
    let op = caller_op(caller, "undo", new_op_id_in(store), unix_seconds(store), moves);
    apply_protected_in(git, store, &op, protected)
}
