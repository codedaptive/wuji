use wuji_api::FileSystem;
use crate::JoinRunError;
use std::path::Path;

pub(crate) fn remove_join_state(fs: &dyn FileSystem, path: &Path) -> Result<(), JoinRunError> {
    fs.remove_file(path).map(|_| ()).map_err(|source| JoinRunError::StateRemove { path: path.to_path_buf(), source })
}
