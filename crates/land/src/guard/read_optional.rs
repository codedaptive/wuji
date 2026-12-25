use std::path::Path;

use wuji_api::FileSystem;
use wuji_types::GuardError;

pub(crate) fn read_optional(fs: &dyn FileSystem, path: &Path) -> Result<Option<Vec<u8>>, GuardError> {
    fs.read(path).map_err(|error| GuardError::Io { path: path.to_path_buf(), error })
}
