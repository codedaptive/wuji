//! tear_down_folders: removes each folder of a teardown in order, its lock file off first.
//! No unit test: it writes files and runs git. Covered by the removal, sweep and attempts ZITs in tests/folders/.

use gitio::Git;

use super::Teardown;
use crate::make::{remove_locked_worktree, FolderError};

/// Removes each of `folders` in order with remove_locked_worktree (its lock file deleted, then git's worktree
/// remove without force; for a gone folder git removes only its entry). Stops at the first refusal and returns its
/// error (Git, naming the folder in git's args, with that folder's lock file written back as remove_locked_worktree says); the folders before it
/// stay removed. Safe to repeat: a removed folder is no longer listed, so a caller that rebuilds the list from git's
/// worktree list does not offer it again.
pub(crate) fn tear_down_folders(git: &Git, folders: &[Teardown]) -> Result<(), FolderError> {
    for folder in folders {
        remove_locked_worktree(git, &folder.path, &folder.admin_dir)?;
    }
    Ok(())
}
