use std::path::{Path, PathBuf};

use wuji_api::{FileSystem, GitRepo};
use wuji_types::FolderError;

use super::write_folder_lock::write_folder_lock;

pub(crate) fn new_record_dir<G: GitRepo + ?Sized>(
    git: &G,
    fs: &dyn FileSystem,
    path: &Path,
) -> Result<(PathBuf, u64), FolderError> {
    let git_dir = git.git_dir(path).map_err(FolderError::Git)?;
    let volume = fs.volume_of(path).map_err(|source| FolderError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    write_folder_lock(fs, &git_dir)?;
    Ok((git_dir, volume))
}
