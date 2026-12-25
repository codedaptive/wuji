use wuji_api::FileSystem;
use crate::join_state_path::join_state_path;
use wuji_types::JoinRunError;
use std::path::{Path, PathBuf};

pub(crate) fn write_join_state(fs: &dyn FileSystem, git_dir: &Path, text: &str) -> Result<PathBuf, JoinRunError> {
    let path = join_state_path(git_dir);
    match fs.write_whole(&path, text.as_bytes()) {
        Ok(()) => Ok(path),
        Err(source) => Err(JoinRunError::StateWrite { path, source }),
    }
}
