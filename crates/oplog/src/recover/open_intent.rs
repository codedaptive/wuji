use std::path::Path;
use wuji_types::{OplogError, RefMove};

pub fn open_intent(common: &Path, op_id: &str) -> Result<Option<Vec<RefMove>>, OplogError> {
    super::open_intent_in(oplog_files::Files::at(common).store(), op_id)
}
