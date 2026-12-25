use wuji_types::{MarkedRecord, ValuedRecord};

pub(crate) fn local_valued_records(records: &[MarkedRecord]) -> Vec<ValuedRecord> {
    records
        .iter()
        .filter(|m| !m.is_remote_marked())
        .map(|m| ValuedRecord { record: m.record.clone(), values: m.values.clone() })
        .collect()
}
