use wuji_api::OplogStore;
use wuji_types::{OplogError, ValuedLog};
use super::decode_valued_log;

pub fn read_valued_log_in(store: OplogStore<'_>) -> Result<ValuedLog, OplogError> {
    decode_valued_log(&store.log.read()?.unwrap_or_default())
}
