use wuji_api::OplogStore;
use wuji_types::MarkedLog;
use super::decode_marked_log;
use crate::OplogError;

pub fn read_marked_log_in(store: OplogStore<'_>) -> Result<MarkedLog, OplogError> {
    decode_marked_log(&store.log.read()?.unwrap_or_default())
}
