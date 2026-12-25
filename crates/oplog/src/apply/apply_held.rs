use wuji_api::OplogStore;
use wuji_types::{check_ref_names, ApplyOutcome, Op, OplogError, ValuedOutcome};
use super::{find_local_done, transact_and_close};
use crate::store::{append_marked_record, intent_record, read_marked_log_in};

pub(crate) fn apply_held<G: ?Sized + wuji_api::GitRefs>(
    git: &G,
    store: OplogStore<'_>,
    op: &Op,
    values: &[(String, String)],
) -> Result<ValuedOutcome, OplogError> {
    if let Some(done) = find_local_done(&read_marked_log_in(store)?.records, &op.key) {
        return Ok(ValuedOutcome {
            outcome: ApplyOutcome::Repeated(done.record.clone()),
            values: done.values.clone(),
        });
    }
    check_ref_names(&op.moves, |r| git.check_ref_format(r))?;
    let intent = intent_record(op);
    append_marked_record(store, &intent, values, None)?;
    Ok(ValuedOutcome {
        outcome: transact_and_close(git, store, op, &intent, values)?,
        values: values.to_vec(),
    })
}
