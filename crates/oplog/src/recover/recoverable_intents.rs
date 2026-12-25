use wuji_types::{open_unremoted_intents, MarkedRecord, ValuedRecord};

pub(crate) fn recoverable_intents(records: &[MarkedRecord]) -> Vec<ValuedRecord> {
    open_unremoted_intents(records)
        .into_iter()
        .map(|m| ValuedRecord { record: m.record.clone(), values: m.values.clone() })
        .collect()
}
