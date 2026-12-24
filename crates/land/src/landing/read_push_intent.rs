use crate::landing::{push_key_moves_to, PublishError, PushIntentState};
use crate::squash::LandRefs;
use wuji_api::LogOps;
use wuji_types::{open_intents, Oid, OpPhase, OpRecord};

pub(crate) fn read_push_intent<L: ?Sized + LogOps>(
    log: &L,
    refs: &LandRefs,
    new: &Oid,
) -> Result<PushIntentState, PublishError> {
    let marked = log.read_marked_log().map_err(PublishError::Oplog)?.records;
    let records: Vec<OpRecord> = marked
        .into_iter()
        .filter(|m| m.remote.is_some() && push_key_moves_to(refs, &m.record.key, new))
        .map(|m| m.record)
        .collect();
    if let Some(open) = open_intents(&records).last() {
        return Ok(PushIntentState::Open { op_id: open.op_id.clone() });
    }
    Ok(if records.iter().any(|r| r.phase == OpPhase::Done) { PushIntentState::Done } else { PushIntentState::Absent })
}
