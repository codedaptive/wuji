use wuji_api::LogOps;
use wuji_types::LockName;

use super::{with_named_lock, FolderError, LockWait};

pub(crate) fn with_folders_lock<T, L: LogOps>(
    log: &L,
    key: &str,
    wait: LockWait<'_>,
    work: impl FnOnce() -> Result<T, FolderError>,
) -> Result<T, FolderError> {
    with_named_lock(log, &LockName::Folders, key, wait, work)
}
