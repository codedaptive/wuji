use wuji_api::LogOps;

use wuji_types::{find_local_done_in, FolderError, MarkedRecord};

pub(crate) fn done_remove<L: LogOps + ?Sized>(log: &L, key: &str) -> Result<Option<MarkedRecord>, FolderError> {
    let marked = log.read_marked_log().map_err(FolderError::Oplog)?;
    Ok(find_local_done_in(&marked.records, key).cloned())
}
