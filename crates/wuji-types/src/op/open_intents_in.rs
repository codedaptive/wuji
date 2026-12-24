use std::collections::HashSet;

use super::{OpPhase, OpRecord};

pub fn open_intents_in<R>(records: &[R], record: fn(&R) -> &OpRecord) -> Vec<&R> {
    let mut closed: HashSet<&str> = HashSet::new();
    let mut open = Vec::new();
    for item in records.iter().rev() {
        let r = record(item);
        match r.phase {
            OpPhase::Intent if !closed.contains(r.op_id.as_str()) => open.push(item),
            OpPhase::Intent => {}
            OpPhase::Done | OpPhase::Failed => {
                closed.insert(r.op_id.as_str());
            }
        }
    }
    open.reverse();
    open
}
