//! read_push_intent: where the push intent for one move of the remote's origin branch stands in the op log, for
//! publish and for a hotfix.
//! No unit test: it reads the op log. Covered by tests/publish_zit: repeats.rs
//! open_push_intent_refuses_push_off_then_push_on_finishes (Open, then Done) and
//! push_off_killed_after_origin_move_finishes_push_on_without_push (Absent); publishing.rs
//! publish_moves_the_remote_then_the_local_origin_and_cleans_up (Done) and the open-intent cases through
//! settle_push_intent; and read_landing_status's, by status.rs
//! killed_inside_the_push_the_landing_status_names_the_open_intent (Open, from a real kill) and
//! with_no_publish_in_progress_the_landing_status_carries_no_intent (Absent); and by tests/hotfix_zit: intents.rs
//! (Open, settled on push on, refused on push off) and publishing.rs (Done after the push).

use crate::landing::{publish_push_key, PublishError, PushIntentState};
use crate::squash::LandRefs;
use gitio::Oid;
use oplog::{open_intents, read_marked_log, OpPhase, OpRecord};
use std::path::Path;

/// The key is publish_push_key's for the move from `expected` to `new`. Among the log's records with that key and a
/// remote mark: the last open intent is Open { op_id }; else any done record is Done; else Absent, a history of
/// failed pushes only included. Reading the log failing is Oplog.
pub(crate) fn read_push_intent(
    common: &Path,
    refs: &LandRefs,
    expected: &Oid,
    new: &Oid,
) -> Result<PushIntentState, PublishError> {
    let key = publish_push_key(refs, expected, new);
    let marked = read_marked_log(common).map_err(PublishError::Oplog)?.records;
    let records: Vec<OpRecord> =
        marked.into_iter().filter(|m| m.remote.is_some() && m.record.key == key).map(|m| m.record).collect();
    if let Some(open) = open_intents(&records).last() {
        return Ok(PushIntentState::Open { op_id: open.op_id.clone() });
    }
    Ok(if records.iter().any(|r| r.phase == OpPhase::Done) { PushIntentState::Done } else { PushIntentState::Absent })
}
