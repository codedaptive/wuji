use std::path::Path;
use wuji_types::ValuedLog;
use super::read_valued_log_in;
use crate::OplogError;

pub fn read_valued_log(common: &Path) -> Result<ValuedLog, OplogError> {
    read_valued_log_in(oplog_files::Files::at(common).store())
}
