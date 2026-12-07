//! Removes a folder's worktree through git, taking its lock file away first and putting it back when git refuses.
//! No unit test: it writes files and runs git. tests/folders/removal.rs covers the lock file kept on git's refusal;
//! the remove, keep and drop_attempts ZITs cover removal of a locked folder.

use std::io::ErrorKind;
use std::path::Path;

use gitio::Git;

use super::FolderError;

/// Removes the worktree at `folder` without force. git refuses to remove a locked worktree, so `<git dir>/locked`
/// (write_folder_lock's file) is read and deleted just before git's remove, and its bytes written back when git
/// refuses; that refusal is Git with git's error. No lock file is a folder made without one, removed as it is. A
/// read or delete of the lock file that fails, other than its absence, is Io naming the file, with nothing removed;
/// a failed write-back is Io naming the file. A kill between the delete and git's remove leaves the folder unlocked,
/// as every folder made without a lock file is; WO-folders-8 phase B puts these two steps in one journalled op
/// (SPEC-folders WO-folders-8, "The teardown's order").
pub(crate) fn remove_locked_worktree(git: &Git, folder: &Path) -> Result<(), FolderError> {
    let path = git.git_dir(folder).map_err(FolderError::Git)?.join("locked");
    let lock = match std::fs::read(&path) {
        Ok(bytes) => Some(bytes),
        Err(source) if source.kind() == ErrorKind::NotFound => None,
        Err(source) => return Err(FolderError::Io { path, source }),
    };
    if lock.is_some() {
        if let Err(source) = std::fs::remove_file(&path) {
            return Err(FolderError::Io { path, source });
        }
    }
    let Err(refusal) = git.worktree_remove(folder, false) else {
        return Ok(());
    };
    if let Some(bytes) = lock {
        std::fs::write(&path, bytes).map_err(|source| FolderError::Io { path, source })?;
    }
    Err(FolderError::Git(refusal))
}
