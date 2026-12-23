use wuji_api::OplogStore;



use super::{caller_op, find_undo_target, plan_undo, refuse_evidence_moves, OpCaller};
use wuji_types::{ApplyOutcome, ProtectedRef};
use crate::apply::{find_done_record, new_op_id_in};
use crate::protect::apply_protected_in;
use crate::store::{read_op_log_in, read_ref_value, unix_seconds, OplogError};

pub fn undo_in<G: ?Sized + wuji_api::GitRefs + wuji_api::GitHistory>(
    git: &G,
    store: OplogStore<'_>,
    scope: &[String],
    caller: &OpCaller,
    protected: &[ProtectedRef],
) -> Result<ApplyOutcome, OplogError> {
    let records = read_op_log_in(store)?.records;
    if let Some(done) = find_done_record(&records, &caller.key) {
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
