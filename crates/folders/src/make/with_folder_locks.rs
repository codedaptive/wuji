use wuji_api::LogOps;

use super::with_folder_lock;
use wuji_types::{FolderError, LockWait};

pub(crate) fn with_folder_locks<T, L: LogOps>(
    log: &L,
    ids: &[String],
    key: &str,
    wait: LockWait<'_>,
    work: impl FnOnce() -> Result<T, FolderError>,
) -> Result<T, FolderError> {
    let Some((id, remaining)) = ids.split_first() else {
        return work();
    };
    with_folder_lock(log, id, key, wait, || {
        with_folder_locks(log, remaining, key, wait, work)
    })
}
