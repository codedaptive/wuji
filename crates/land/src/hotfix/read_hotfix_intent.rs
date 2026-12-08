//! read_hotfix_intent: where a hotfix's push intent stands in the op log.
//! No unit test: it reads the op log. Covered by tests/hotfix_zit: publishing.rs
//! hotfix_pushes_evidence_and_moves_both_branches_in_one_op (Done after the push) and kills.rs
//! killed_between_push_and_local_move_recovers_once (Done on the repeat, the push not made again).

use crate::landing::{publish_push_op, PublishError, PushIntentState};
use crate::squash::LandRefs;
use gitio::Oid;
use oplog::{open_intents, read_marked_log, ChangeId, OpPhase, OpRecord};
use std::path::Path;

/// The key is that of the op publish_push_op builds for moving the remote's origin branch from `origin` (O) to
/// `hotfix` (H), as publish's push intent is keyed; the key holds no change ID, op id, actor or time, so placeholders
/// stand in for them. Among the log's records with that key and a remote mark: the last open intent is
/// Open { op_id }; else any done record is Done; else Absent. Reading the log failing is Oplog.
pub(crate) fn read_hotfix_intent(
    common: &Path,
    refs: &LandRefs,
    origin: &Oid,
    hotfix: &Oid,
) -> Result<PushIntentState, PublishError> {
    let key = publish_push_op(refs, origin, hotfix, &ChangeId::from_bytes([0; 16]), String::new(), "", 0).key;
    let marked = read_marked_log(common).map_err(PublishError::Oplog)?.records;
    let records: Vec<OpRecord> =
        marked.into_iter().filter(|m| m.remote.is_some() && m.record.key == key).map(|m| m.record).collect();
    if let Some(open) = open_intents(&records).last() {
        return Ok(PushIntentState::Open { op_id: open.op_id.clone() });
    }
    Ok(if records.iter().any(|r| r.phase == OpPhase::Done) { PushIntentState::Done } else { PushIntentState::Absent })
}
