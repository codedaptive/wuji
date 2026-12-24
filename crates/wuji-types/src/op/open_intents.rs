use super::{open_intents_in, OpRecord};

pub fn open_intents(records: &[OpRecord]) -> Vec<&OpRecord> {
    open_intents_in(records, |r| r)
}
