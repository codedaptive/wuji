use std::path::{Path, PathBuf};

use wuji_types::{LockName, LockError};
use super::lock_path_in;

pub fn lock_path(common: &Path, name: &LockName) -> Result<PathBuf, LockError> {
    lock_path_in(oplog_files::Files::at(common).store(), name)
}
