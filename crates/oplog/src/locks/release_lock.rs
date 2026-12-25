use wuji_types::LockError;
use super::{release_lock_in, AcquiredLock};

pub fn release_lock(lock: &AcquiredLock) -> Result<(), LockError> {
    release_lock_in(oplog_files::Files::of_lock(&lock.path).store(), lock)
}
