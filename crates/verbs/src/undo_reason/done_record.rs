use wuji_types::{OpPhase, ValuedRecord};

pub fn done_record<'a>(records: &'a [ValuedRecord], op_id: &str) -> Option<&'a ValuedRecord> {
    records.iter().rev().find(|valued| valued.record.phase == OpPhase::Done && valued.record.op_id == op_id)
}
