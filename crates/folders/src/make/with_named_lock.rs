use std::path::Path;
use std::time::Duration;

use gitio::Git;
use oplog::{with_lock_waiting, HeldLockError, LockName, PidProbe};

use super::FolderError;

pub(crate) fn with_named_lock<T>(
    git: &Git,
    common: &Path,
    name: &LockName,
    key: &str,
    folders_wait: Duration,
    pids: &dyn PidProbe,
    work: impl FnOnce() -> Result<T, FolderError>,
) -> Result<T, FolderError> {
    with_lock_waiting(git, common, name, key, folders_wait, pids, work).map_err(|e| match e {
        HeldLockError::Lock(e) => FolderError::Lock(e),
        HeldLockError::Oplog(e) => FolderError::Oplog(e),
        HeldLockError::Work(e) => e,
    })
}
