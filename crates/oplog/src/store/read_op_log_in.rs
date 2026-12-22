use wuji_api::OplogStore;
use super::{OpLog, plain_log, read_valued_log_in};
use crate::OplogError;

pub fn read_op_log_in(store: OplogStore<'_>) -> Result<OpLog, OplogError> {
    read_valued_log_in(store).map(plain_log)
}
