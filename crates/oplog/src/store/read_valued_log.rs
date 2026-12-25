use std::path::Path;
use wuji_types::{OplogError, ValuedLog};
use super::read_valued_log_in;

pub fn read_valued_log(common: &Path) -> Result<ValuedLog, OplogError> {
    read_valued_log_in(oplog_files::Files::at(common).store())
}
