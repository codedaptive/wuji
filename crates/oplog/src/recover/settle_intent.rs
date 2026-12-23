use wuji_api::OplogStore;



use super::{decide_recovery, recovery_close_valued};
use wuji_types::{OpRecord, ValuedRecord};
use crate::store::{append_marked_record, read_ref_value, unix_seconds, OplogError};

pub(crate) fn settle_intent<G: ?Sized + wuji_api::GitRefs>(
    git: &G,
    store: OplogStore<'_>,
    intent: &ValuedRecord,
) -> Result<OpRecord, OplogError> {
    let refs = intent
        .record
        .moves
        .iter()
        .map(|m| Ok((m.clone(), read_ref_value(git, &m.refname)?)))
        .collect::<Result<Vec<_>, OplogError>>()?;
    let closing = recovery_close_valued(intent, decide_recovery(&refs), unix_seconds(store))?;
    append_marked_record(store, &closing.record, &closing.values, None)?;
    Ok(closing.record)
}
