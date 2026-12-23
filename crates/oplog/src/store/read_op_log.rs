use std::path::Path;
use wuji_types::OpLog;
use super::read_op_log_in;
use crate::OplogError;

pub fn read_op_log(common: &Path) -> Result<OpLog, OplogError> {
    read_op_log_in(oplog_files::Files::at(common).store())
}
