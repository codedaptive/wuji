use wuji_api::LogOps;
use wuji_types::{HeldLockError, LockName};

use super::{FolderError, LockWait};

pub(crate) fn with_named_lock<T, L: LogOps>(
    log: &L,
    name: &LockName,
    key: &str,
    wait: LockWait<'_>,
    work: impl FnOnce() -> Result<T, FolderError>,
) -> Result<T, FolderError> {
    log.with_lock_notifying(name, key, wait.bound, |holder| (wait.notify)(name, holder), work)
        .map_err(|e| match e {
            HeldLockError::Lock(e) => FolderError::Lock(e),
            HeldLockError::Oplog(e) => FolderError::Oplog(e),
            HeldLockError::Work(e) => e,
        })
}
