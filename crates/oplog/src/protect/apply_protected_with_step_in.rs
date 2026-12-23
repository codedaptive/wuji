use wuji_api::OplogStore;
use wuji_types::{
    check_ref_moves, check_ref_names, ApplyOutcome, Op, OpPhase, OpResult, ProtectedRef, ValuedOutcome,
};
use crate::apply::{find_done_in, hold_oplog, transact_and_close};
use crate::store::{
    append_marked_record, close_record, intent_record, read_valued_log_in, unix_seconds, OplogError,
};

pub fn apply_protected_with_step_in<G: ?Sized + wuji_api::GitRefs + wuji_api::GitHistory>(
    git: &G,
    store: OplogStore<'_>,
    op: &Op,
    protected: &[ProtectedRef],
    values: &[(String, String)],
    step: impl FnOnce() -> Result<(), OplogError>,
) -> Result<ValuedOutcome, OplogError> {
    hold_oplog(store, &op.key, || {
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
        check_ref_names(&op.moves, |r| git.check_ref_format(r))?;
        let intent = intent_record(op);
        append_marked_record(store, &intent, values, None)?;
        if let Err(e) = step() {
            let why = OpResult::StepRefused { why: e.to_string() };
            let closed = close_record(&intent, OpPhase::Failed, why, unix_seconds(store));
            let _ = append_marked_record(store, &closed, values, None);
            return Err(e);
        }
        Ok(ValuedOutcome {
            outcome: transact_and_close(git, store, op, &intent, values)?,
            values: values.to_vec(),
        })
    })
}
