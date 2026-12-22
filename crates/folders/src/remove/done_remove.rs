use std::path::Path;

use oplog::{read_valued_log, OpPhase, ValuedRecord};

use crate::make::FolderError;

pub(crate) fn done_remove(common: &Path, key: &str) -> Result<Option<ValuedRecord>, FolderError> {
    Ok(read_valued_log(common)
        .map_err(FolderError::Oplog)?
        .records
        .into_iter()
        .find(|entry| entry.record.phase == OpPhase::Done && entry.record.key == key))
}
