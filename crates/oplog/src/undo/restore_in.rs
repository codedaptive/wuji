use wuji_api::OplogStore;
use super::{
    caller_op, check_restore_ref_names, local_records_in, plan_restore, refuse_evidence_moves, OpCaller,
};
use wuji_types::{ApplyOutcome, OplogError, ProtectedRef};
use crate::apply::{find_done_record, new_op_id_in};
use crate::protect::apply_protected_in;
use crate::store::{read_ref_value, unix_seconds};

pub fn restore_in<G: ?Sized + wuji_api::GitRefs + wuji_api::GitHistory>(
    git: &G,
    store: OplogStore<'_>,
    op_id: &str,
    refs: &[String],
    caller: &OpCaller,
    protected: &[ProtectedRef],
) -> Result<ApplyOutcome, OplogError> {
    let records = local_records_in(store)?;
    if let Some(done) = find_done_record(&records, &caller.key) {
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
