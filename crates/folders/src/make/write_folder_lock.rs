//! Locks a folder in git, so git never prunes its entry on absence alone.
//! No unit test: it writes a real file. tests/folders/make.rs covers a made folder carrying the lock file.

use std::path::Path;

use super::FolderError;

/// Writes `<git_dir>/locked` holding "ccwuji folder" and one newline: gitrepository-layout's lock, the file
/// `git worktree lock --reason` writes. git's prune, and gc's run of it, leave a locked worktree's entry alone
/// while its folder is missing. A failure is Io naming the file.
pub(crate) fn write_folder_lock(git_dir: &Path) -> Result<(), FolderError> {
    let path = git_dir.join("locked");
    std::fs::write(&path, "ccwuji folder\n").map_err(|source| FolderError::Io { path, source })
}
