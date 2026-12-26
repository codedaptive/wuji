pub fn release_held_lock(lock: &oplog::AcquiredLock) -> Result<(), wuji_types::LockError> {
    oplog::release_lock_in(oplog_files::Files::of_lock(&lock.path).store(), lock)
}
