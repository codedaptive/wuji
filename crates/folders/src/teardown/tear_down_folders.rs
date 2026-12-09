//! tear_down_folders: removes each folder of a teardown in order, setting present ones aside where named.
//! No unit test: it writes files and runs git. Covered by the removal, sweep, attempts and set-aside ZITs in
//! tests/folders/.

use std::path::Path;

use gitio::Git;

use super::{set_aside_folder, SetAside, Teardown};
use crate::make::FolderError;

/// Removes each of `folders` in order with set_aside_folder for the op `op_id` with `key`: a present folder with a
/// set-aside name is set aside and its entry removed; any other is removed in place (its lock file deleted, then
/// git's worktree remove without force; for a gone folder git removes only its entry). Answers the folders set aside,
/// in order. Stops at the first refusal and returns its error (Git naming the folder in git's args, or
/// set_aside_folder's MoveRefused or Io, with that folder's lock file as remove_locked_worktree leaves it); the folders
/// before it stay removed, and those set aside keep their record files for sweep_set_aside. Safe to repeat: a removed
/// folder is no longer listed, so a caller that rebuilds the list from git's worktree list does not offer it again.
pub(crate) fn tear_down_folders(
    git: &Git,
    common: &Path,
    op_id: &str,
    key: &str,
    folders: &[Teardown],
) -> Result<Vec<SetAside>, FolderError> {
    let mut set_aside = Vec::new();
    for folder in folders {
        set_aside.extend(set_aside_folder(git, common, op_id, key, folder)?);
    }
    Ok(set_aside)
}
