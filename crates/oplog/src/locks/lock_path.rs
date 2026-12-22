use std::path::{Path, PathBuf};

use super::{lock_path_in, LockError, LockName};

pub fn lock_path(common: &Path, name: &LockName) -> Result<PathBuf, LockError> {
    lock_path_in(oplog_files::Files::at(common).store(), name)
}
