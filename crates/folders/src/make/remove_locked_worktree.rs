//! Removes a folder's worktree through git, taking its lock file away first and putting it back when git refuses.
//! Only set_aside_folder and set_aside_unchecked call it: for a folder removed in place, and for the entry of a folder
//! set aside, after its rename.
//! No unit test: it writes files and runs git. tests/folders/removal.rs covers the lock file kept on git's refusal;
//! the teardown ZITs (removal, sweep and attempts) cover removal of a locked folder, present or gone.

use std::io::ErrorKind;
use std::path::Path;

use gitio::Git;

use super::FolderError;

/// Removes the worktree at `folder` without force. `lock_dir` is the folder's admin folder under
/// `<common>/worktrees/`: its git dir while the folder is there, and still there when the folder is gone. git refuses
/// to remove a locked worktree, so `<lock_dir>/locked` (write_folder_lock's file) is read and deleted just before
/// git's remove, and its bytes written back when git refuses; that refusal is Git with git's error. When the
/// write-back fails, the answer is Io naming the lock file (SPEC-folders WO-folders-8 "A refused step"), and the
/// folder is then left unlocked, as one made without a lock file is. No lock file is a folder made without one,
/// removed as it is. A read or delete of the lock file that fails, other than its absence, is Io naming the file,
/// with nothing removed.
pub(crate) fn remove_locked_worktree(git: &Git, folder: &Path, lock_dir: &Path) -> Result<(), FolderError> {
    let path = lock_dir.join("locked");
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
        if let Err(source) = std::fs::write(&path, bytes) {
            return Err(FolderError::Io { path, source });
        }
    }
    Err(FolderError::Git(refusal))
}
