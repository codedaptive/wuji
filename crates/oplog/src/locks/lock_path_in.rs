use std::path::PathBuf;
use wuji_api::OplogStore;
use wuji_types::{lock_file_name, LockName};
use super::LockError;

pub fn lock_path_in(store: OplogStore<'_>, name: &LockName) -> Result<PathBuf, LockError> {
    Ok(store.locks.path(&lock_file_name(name)?))
}
