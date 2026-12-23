use wuji_api::OplogStore;
use wuji_types::{check_ref_moves, ApplyOutcome, Op, ProtectedRef, ValuedOutcome};
use crate::apply::find_done_in;
use crate::store::{read_valued_log_in, OplogError};

pub fn apply_protected_with_values_in<G: ?Sized + wuji_api::GitRefs + wuji_api::GitHistory>(
    git: &G,
    store: OplogStore<'_>,
    op: &Op,
    protected: &[ProtectedRef],
    values: &[(String, String)],
) -> Result<ValuedOutcome, OplogError> {
    if let Some(done) = find_done_in(&read_valued_log_in(store)?.records, &op.key, |v| &v.record) {
        return Ok(ValuedOutcome {
            outcome: ApplyOutcome::Repeated(done.record.clone()),
            values: done.values.clone(),
        });
    }
    check_ref_moves(&op.moves)?;
    wuji_types::check_protected_moves(
        &op.moves, protected, |n| git.read_ref(n), |a, b| git.merge_base(a, b),
    )?;
    crate::apply::apply_with_values_in(git, store, op, values)
}
