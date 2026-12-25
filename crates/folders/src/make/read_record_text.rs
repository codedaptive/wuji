use std::path::{Path, PathBuf};

use wuji_api::FileSystem;
use wuji_types::FolderError;

use crate::record::{record_path, utf8_text};

pub(crate) fn read_record_text(
    fs: &dyn FileSystem,
    git_dir: &Path,
) -> Result<Option<(PathBuf, String)>, FolderError> {
    let path = record_path(git_dir);
    let Some(bytes) = fs.read(&path).map_err(|source| FolderError::Io { path: path.clone(), source })? else {
        return Ok(None);
    };
    match utf8_text(bytes) {
        Ok(text) => Ok(Some((path, text))),
        Err(source) => Err(FolderError::Io { path, source }),
    }
}
