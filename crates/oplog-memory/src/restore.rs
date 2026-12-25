use crate::{
    apply_core::apply_core, check_restore_ref_names::check_restore_ref_names,
    local_records::local_records, LogMemory,
};
use wuji_api::{GitHistory, GitRefs, LogOps};
use wuji_types::{
    caller_op, find_done_in, plan_restore, refuse_evidence_moves, ApplyOutcome, OpCaller,
    OplogError, ProtectedRef,
};

pub(crate) fn restore<G: ?Sized + GitRefs + GitHistory>(
    log: &LogMemory<'_, G>, op_id: &str, refs: &[String], caller: &OpCaller,
    protected: &[ProtectedRef],
) -> Result<ApplyOutcome, OplogError> {
    log.check_failure("restore")?;
    let records = local_records(log);
    if let Some(done) = find_done_in(&records, &caller.key, |r| r) {
        return Ok(ApplyOutcome::Repeated(done.clone()));
    }
    check_restore_ref_names(log.git, refs)?;
    let current = refs.iter()
        .map(|r| Ok((r.clone(), log.git.read_ref(r).map_err(OplogError::Git)?)))
        .collect::<Result<Vec<_>, OplogError>>()?;
    let moves = plan_restore(&records, op_id, &current)?;
    refuse_evidence_moves(&moves)?;
    let op = caller_op(caller, "restore", log.new_op_id(), log.unix_now(), moves);
    Ok(apply_core(log, "restore", &op, protected, &[], || Ok(()))?.outcome)
}
