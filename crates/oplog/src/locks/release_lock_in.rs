use super::file_name::file_name;
use super::read_lock_file::read_lock_file;
use wuji_types::LockError;
use super::AcquiredLock;
use wuji_api::OplogStore;

pub fn release_lock_in(store: OplogStore<'_>, lock: &AcquiredLock) -> Result<(), LockError> {
    let path = &lock.path;
    let holder = read_lock_file(store.locks, path)?;
    if holder.as_ref() != Some(&lock.record) {
        return Err(LockError::NotOurs { path: path.clone(), holder });
    }
    if !store.locks.remove(file_name(path)?)? {
        return Err(LockError::NotOurs { path: path.clone(), holder: None });
    }
    Ok(())
}
