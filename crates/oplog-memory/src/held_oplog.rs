use crate::LogMemory;
use std::time::Duration;
use wuji_api::{GitHistory, GitRefs, LogOps};
use wuji_types::{HeldLockError, LockName, OplogError};

pub(crate) fn held_oplog<G: ?Sized + GitRefs + GitHistory, T>(
    log: &LogMemory<'_, G>, key: &str, work: impl FnOnce() -> Result<T, OplogError>,
) -> Result<T, OplogError> {
    log.with_lock_waiting(&LockName::Oplog, key, Duration::ZERO, work).map_err(|error| match error {
        HeldLockError::Lock(error) => OplogError::Lock(error),
        HeldLockError::Work(error) | HeldLockError::Oplog(error) => error,
    })
}
