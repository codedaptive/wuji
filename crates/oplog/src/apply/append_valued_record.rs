use std::path::Path;
use wuji_types::OpRecord;
use crate::OplogError;

pub fn append_valued_record(
    common: &Path,
    r: &OpRecord,
    values: &[(String, String)],
) -> Result<(), OplogError> {
    super::append_valued_record_in(oplog_files::Files::at(common).store(), r, values)
}
