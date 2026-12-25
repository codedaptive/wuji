use wuji_types::{open_unremoted_intents, MarkedRecord, ValuedRecord};

use crate::local_valued_records;

pub fn recovered_records<E>(
    records: &[MarkedRecord],
    close: impl Fn(&MarkedRecord) -> Result<Option<ValuedRecord>, E>,
) -> Result<Vec<ValuedRecord>, E> {
    let mut settled = local_valued_records(records);
    for intent in open_unremoted_intents(records) {
        settled.extend(close(intent)?);
    }
    Ok(settled)
}
