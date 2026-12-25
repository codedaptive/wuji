use std::path::Path;

use wuji_api::{FileSystem, GitFolder};

use wuji_types::FolderError;

pub(crate) fn remove_locked_worktree<G: GitFolder + ?Sized>(
    git: &G,
    fs: &dyn FileSystem,
    folder: &Path,
    lock_dir: &Path,
) -> Result<(), FolderError> {
    let path = lock_dir.join("locked");
    let io = |source| FolderError::Io { path: path.clone(), source };
    let lock = fs.read(&path).map_err(io)?;
    if lock.is_some() {
        fs.remove_file(&path).map_err(io)?;
    }
    let Err(refusal) = git.worktree_remove(folder, false) else {
        return Ok(());
    };
    if let Some(bytes) = lock {
        fs.write_whole(&path, &bytes).map_err(io)?;
    }
    Err(FolderError::Git(refusal))
}
