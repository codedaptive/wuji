use std::path::Path;
use super::io_error::io_error;
use wuji_types::LockError;

pub(super) fn file_name(path: &Path) -> Result<&str, LockError> {
    path.file_name().and_then(|name| name.to_str())
        .ok_or_else(|| io_error(path, std::io::Error::other("invalid lock file name")))
}
