use crate::{apply_core::apply_core, local_records::local_records, LogMemory};
use wuji_api::{GitHistory, GitRefs, LogOps};
use wuji_types::{
    caller_op, find_done_in, find_undo_target, plan_undo, refuse_evidence_moves, ApplyOutcome,
    OpCaller, OplogError, ProtectedRef,
};

pub(crate) fn undo<G: ?Sized + GitRefs + GitHistory>(
    log: &LogMemory<'_, G>, scope: &[String], caller: &OpCaller, protected: &[ProtectedRef],
) -> Result<ApplyOutcome, OplogError> {
    log.check_failure("undo")?;
    let records = local_records(log);
    if let Some(done) = find_done_in(&records, &caller.key, |r| r) {
        return Ok(ApplyOutcome::Repeated(done.clone()));
    }
    let target = find_undo_target(&records, scope)
        .ok_or_else(|| OplogError::NothingToUndo { refs: scope.to_vec() })?;
    let current = records[target].moves.iter()
        .map(|m| Ok((m.refname.clone(), log.git.read_ref(&m.refname).map_err(OplogError::Git)?)))
        .collect::<Result<Vec<_>, OplogError>>()?;
    let moves = plan_undo(&records, target, &current)?;
    refuse_evidence_moves(&moves)?;
    let op = caller_op(caller, "undo", log.new_op_id(), log.unix_now(), moves);
    Ok(apply_core(log, "undo", &op, protected, &[], || Ok(()))?.outcome)
}
