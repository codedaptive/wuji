use std::path::Path;
use wuji_types::OpRecord;
use crate::OplogError;

pub fn append_op_record(common: &Path, r: &OpRecord) -> Result<(), OplogError> {
    super::append_op_record_in(oplog_files::Files::at(common).store(), r)
}
