use std::path::{Path, PathBuf};

use wuji_api::FileSystem;
use wuji_types::FolderError;

pub(crate) fn partly_removed(fs: &dyn FileSystem, path: &Path) -> FolderError {
    let mut left: Vec<PathBuf> = fs.list(path).ok().flatten().unwrap_or_default().into_iter().map(PathBuf::from).collect();
    left.sort();
    FolderError::PartlyRemoved { path: path.to_path_buf(), left }
}
