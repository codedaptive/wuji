use super::{open_intents_in, MarkedRecord};

pub fn open_unremoted_intents(records: &[MarkedRecord]) -> Vec<&MarkedRecord> {
    open_intents_in(records, |m| &m.record)
        .into_iter()
        .filter(|m| !m.is_remote_marked())
        .collect()
}
