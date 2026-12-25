use std::path::Path;

use wuji_api::FileSystem;

use wuji_types::FolderError;

pub(crate) fn write_folder_lock(fs: &dyn FileSystem, git_dir: &Path) -> Result<(), FolderError> {
    let path = git_dir.join("locked");
    fs.write_whole(&path, b"ccwuji folder\n").map_err(|source| FolderError::Io { path, source })
}
