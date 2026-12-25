use std::path::Path;

use wuji_types::{OpRecord, OplogError};

use crate::read_local_valued_log;

pub(crate) fn read_local_op_log(common: &Path) -> Result<Vec<OpRecord>, OplogError> {
    Ok(read_local_valued_log(common)?.into_iter().map(|valued| valued.record).collect())
}
