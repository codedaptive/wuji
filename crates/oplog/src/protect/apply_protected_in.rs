use wuji_api::OplogStore;
use wuji_types::{check_ref_moves, ApplyOutcome, Op, OplogError, ProtectedRef};
use crate::store::read_marked_log_in;

pub fn apply_protected_in<G: ?Sized + wuji_api::GitRefs + wuji_api::GitHistory>(
    git: &G,
    store: OplogStore<'_>,
    op: &Op,
    protected: &[ProtectedRef],
) -> Result<ApplyOutcome, OplogError> {
    if let Some(done) = wuji_types::find_local_done_in(&read_marked_log_in(store)?.records, &op.key) {
        return Ok(ApplyOutcome::Repeated(done.record.clone()));
    }
    check_ref_moves(&op.moves)?;
    wuji_types::check_protected_moves(
        &op.moves, protected, |n| git.read_ref(n), |a, b| git.merge_base(a, b),
    )?;
    crate::apply::apply_in(git, store, op)
}
