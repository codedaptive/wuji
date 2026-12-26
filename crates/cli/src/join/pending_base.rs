use wuji_types::{RecordedBase, ValuedRecord};

use super::{joined_zone_base, MoveCause, PendingMove};
use verbs::request_base::op_base;
use verbs::undo_reason::{done_record, reversed_op};

pub(crate) fn pending_base(records: &[ValuedRecord], pending: &PendingMove) -> Result<Option<RecordedBase>, String> {
    let Some(done) = done_record(records, &pending.op_id) else {
        return Ok(None);
    };
    match pending.cause {
        MoveCause::Rebase => match recorded(done)? {
            Some((_, after)) => Ok(Some(after)),
            None if done.record.kind == "join-zone-request" => {
                Ok(joined_zone_base(records, &pending.request_ref, Some(&pending.new))
                    .map(|base| RecordedBase { base, partners: Vec::new() }))
            }
            None => Ok(None),
        },
        MoveCause::Undo => {
            let Some(reversed) = reversed_op(&done.record.reason).and_then(|(_, op_id)| done_record(records, &op_id))
            else {
                return Ok(None);
            };
            Ok(recorded(reversed)?.map(|(before, _)| before))
        }
        MoveCause::FastForward | MoveCause::Absorb | MoveCause::UndoAbsorb | MoveCause::Keep { .. } => Ok(None),
    }
}

/// op_base of `op`, its error naming the op.
fn recorded(op: &ValuedRecord) -> Result<Option<(RecordedBase, RecordedBase)>, String> {
    op_base(op).map_err(|reason| format!("the base op {} recorded cannot be read: {reason}", op.record.op_id))
}
