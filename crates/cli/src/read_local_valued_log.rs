use std::path::Path;

use wuji_types::{OplogError, ValuedRecord};

use crate::local_valued_records;

pub(crate) fn read_local_valued_log(common: &Path) -> Result<Vec<ValuedRecord>, OplogError> {
    Ok(local_valued_records(&oplog::read_marked_log(common)?.records))
}
