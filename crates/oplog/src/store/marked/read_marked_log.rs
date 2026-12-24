use std::path::Path;
use wuji_types::MarkedLog;
use super::read_marked_log_in;
use crate::OplogError;

pub fn read_marked_log(common: &Path) -> Result<MarkedLog, OplogError> {
    read_marked_log_in(oplog_files::Files::at(common).store())
}
