use wuji_api::OplogStore;
use wuji_types::{plain_log, OpLog, OplogError};
use super::read_valued_log_in;

pub fn read_op_log_in(store: OplogStore<'_>) -> Result<OpLog, OplogError> {
    read_valued_log_in(store).map(plain_log)
}
