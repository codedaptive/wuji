use wuji_api::LogOps;

use wuji_types::{OpPhase, ValuedRecord};

use crate::make::FolderError;

pub(crate) fn done_remove<L: LogOps + ?Sized>(log: &L, key: &str) -> Result<Option<ValuedRecord>, FolderError> {
    Ok(log.read_valued_log()
        .map_err(FolderError::Oplog)?
        .records
        .into_iter()
        .find(|entry| entry.record.phase == OpPhase::Done && entry.record.key == key))
}
