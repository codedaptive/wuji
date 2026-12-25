use wuji_api::OplogStore;
use wuji_types::{decode_marked_log, MarkedLog, OplogError};

pub fn read_marked_log_in(store: OplogStore<'_>) -> Result<MarkedLog, OplogError> {
    decode_marked_log(&store.log.read()?.unwrap_or_default())
}
