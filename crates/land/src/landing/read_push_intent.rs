//! read_push_intent: where the push intent moving the remote's origin branch to one commit stands in the op log, for
//! publish and for a hotfix.
//! No unit test: it reads the op log; its key match is push_key_moves_to (push_key_moves_to_tests). Covered by
//! tests/publish_zit: repeats.rs open_push_intent_refuses_push_off_then_push_on_finishes (Open, then Done) and
//! push_off_killed_after_origin_move_finishes_push_on_without_push (Absent); publishing.rs
//! publish_moves_the_remote_then_the_local_origin_and_cleans_up (Done) and the open-intent cases through
//! settle_push_intent; catch_up.rs killed_before_catch_up_push_repeat_closes_failed_then_publishes and
//! killed_after_catch_up_push_repeat_closes_done_and_publishes (a catch-up intent, keyed on the remote's found tip,
//! Open); and read_landing_status's, by status.rs
//! killed_inside_the_push_the_landing_status_names_the_open_intent (Open, from a real kill) and
//! with_no_publish_in_progress_the_landing_status_carries_no_intent (Absent); and by tests/hotfix_zit: intents.rs
//! (Open, settled on push on, refused on push off) and publishing.rs (Done after the push).

use crate::landing::{push_key_moves_to, PublishError, PushIntentState};
use crate::squash::LandRefs;
use gitio::Oid;
use oplog::{open_intents, read_marked_log, OpPhase, OpRecord};
use std::path::Path;

/// Among the log's records with a remote mark whose key moves the origin branch to `new` from any old value
/// (push_key_moves_to: a publish's lease at its expected origin or at the remote's found tip, a hotfix's at its
/// parent): the last open intent is Open { op_id }; else any done record is Done; else Absent, a history of failed
/// pushes only included. Reading the log failing is Oplog.
pub(crate) fn read_push_intent(common: &Path, refs: &LandRefs, new: &Oid) -> Result<PushIntentState, PublishError> {
    let marked = read_marked_log(common).map_err(PublishError::Oplog)?.records;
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
