use wuji_types::{recorded_base, OpBase, RecordedBase, ValuedRecord};

use super::recorded_base_of;

pub fn op_base(op: &ValuedRecord) -> Result<Option<(RecordedBase, RecordedBase)>, String> {
    match recorded_base(op) {
        OpBase::Recorded { before, after } => Ok(Some((recorded_base_of(&before), recorded_base_of(&after)))),
        OpBase::NotRecorded => Ok(None),
        OpBase::Unreadable { reason } => Err(reason),
    }
}
