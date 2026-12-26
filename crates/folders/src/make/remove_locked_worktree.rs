use std::path::{Path, PathBuf};

use wuji_api::{FileSystem, GitFolder};

use super::partly_removed;
use wuji_types::{FolderError, FsEntryKind};

pub(crate) fn remove_locked_worktree<G: GitFolder + ?Sized>(
    git: &G,
    fs: &dyn FileSystem,
    folder: &Path,
    lock_dir: &Path,
) -> Result<(), FolderError> {
    let path = lock_dir.join("locked");
    let io = |path: &PathBuf| {
        let path = path.clone();
        move |source| FolderError::Io { path, source }
    };
    let lock = fs.read(&path).map_err(io(&path))?;
    if lock.is_some() {
        fs.remove_file(&path).map_err(io(&path))?;
    }
    let Err(refusal) = git.worktree_remove(folder, false) else {
        return Ok(());
    };
    match fs.entry(&lock_dir.join("gitdir")) {
        Ok(Some(entry)) if entry.kind == FsEntryKind::File => {}
        Ok(_) => return Err(partly_removed(fs, folder)),
        Err(_) => return Err(FolderError::Git(refusal)),
    }
    if let Some(bytes) = lock {
        fs.write_whole(&path, &bytes).map_err(io(&path))?;
    }
    Err(FolderError::Git(refusal))
}
