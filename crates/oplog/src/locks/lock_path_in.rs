use std::path::PathBuf;
use wuji_api::OplogStore;
use super::{lock_file_name, LockError, LockName};

pub fn lock_path_in(store: OplogStore<'_>, name: &LockName) -> Result<PathBuf, LockError> {
    Ok(store.locks.path(&lock_file_name(name)?))
}
