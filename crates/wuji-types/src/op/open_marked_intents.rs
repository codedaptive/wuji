use super::{open_intents_in, MarkedRecord};

pub fn open_marked_intents(records: &[MarkedRecord]) -> Vec<&MarkedRecord> {
    open_intents_in(records, |m| &m.record)
}
