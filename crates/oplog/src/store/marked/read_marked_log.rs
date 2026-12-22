use std::path::Path;
use super::{MarkedLog, read_marked_log_in};
use crate::OplogError;

pub fn read_marked_log(common: &Path) -> Result<MarkedLog, OplogError> {
    read_marked_log_in(oplog_files::Files::at(common).store())
}
