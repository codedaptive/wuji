use std::path::Path;
use wuji_types::{IntentClose, MarkedRecord};
use crate::OplogError;

pub fn close_intent(common: &Path, op_id: &str, close: IntentClose) -> Result<MarkedRecord, OplogError> {
    super::close_intent_in(oplog_files::Files::at(common).store(), op_id, close)
}
