use std::path::PathBuf;
use wuji_types::{lock_file_name, LockError, LockName};

pub(crate) fn lock_path(name: &LockName) -> Result<PathBuf, LockError> {
    Ok(PathBuf::from(lock_file_name(name)?))
}
