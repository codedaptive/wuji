use wuji_api::OplogStore;

use wuji_types::{close_intent_record, IntentClose, MarkedRecord};
use crate::apply::hold_oplog;
use crate::store::{append_marked_record, read_marked_log_in, unix_seconds, OplogError};

pub fn close_intent_in(store: OplogStore<'_>, op_id: &str, close: IntentClose) -> Result<MarkedRecord, OplogError> {
    hold_oplog(store, op_id, || {
        let closing = close_intent_record(&read_marked_log_in(store)?.records, op_id, close, unix_seconds(store))?;
        append_marked_record(store, &closing.record, &closing.values, closing.remote.as_deref())?;
        Ok(closing)
    })
}
