use wuji_api::OplogStore;
use wuji_types::{decode_valued_log, OplogError, ValuedLog};

pub fn read_valued_log_in(store: OplogStore<'_>) -> Result<ValuedLog, OplogError> {
    decode_valued_log(&store.log.read()?.unwrap_or_default())
}
