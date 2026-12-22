use wuji_api::OplogStore;



use super::{check_protected_moves, ProtectedRef};
use crate::apply::{check_ref_moves, find_done_record, ApplyOutcome};
use crate::store::{read_op_log_in, Op, OplogError};

pub fn apply_protected_in<G: ?Sized + wuji_api::GitRefs + wuji_api::GitHistory>(
    git: &G,
    store: OplogStore<'_>,
    op: &Op,
    protected: &[ProtectedRef],
) -> Result<ApplyOutcome, OplogError> {
    if let Some(done) = find_done_record(&read_op_log_in(store)?.records, &op.key) {
        return Ok(ApplyOutcome::Repeated(done.clone()));
    }
    check_ref_moves(&op.moves)?;
    check_protected_moves(git, &op.moves, protected)?;
    crate::apply::apply_in(git, store, op)
}
