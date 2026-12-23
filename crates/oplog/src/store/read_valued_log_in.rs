use wuji_api::OplogStore;
use wuji_types::ValuedLog;
use super::decode_valued_log;
use crate::OplogError;

pub fn read_valued_log_in(store: OplogStore<'_>) -> Result<ValuedLog, OplogError> {
    decode_valued_log(&store.log.read()?.unwrap_or_default())
}
