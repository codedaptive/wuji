//! listed_wuji_folders: every worktree git lists that carries a Wuji folder record, with that record.
//! No unit test: it runs git and reads each record from disk. Covered by tests/folders/remove_every.rs and
//! tests/folders/uninit_checks.rs, through remove_every_folder and uninit_folder_checks.

use gitio::{Git, Worktree};

use crate::make::{read_folder_record, FolderError};
use crate::record::FolderRecord;

/// Each entry of git's worktree list with its folder record, in list order. A bare entry and one with no admin
/// folder (the main working copy) are left out, as is one whose admin folder holds no record. git's refusal is Git;
/// a record that cannot be read (Io) or does not decode (Record) is returned, since those are faults of the store's
/// own files.
pub(crate) fn listed_wuji_folders(git: &Git) -> Result<Vec<(Worktree, FolderRecord)>, FolderError> {
    let mut folders = Vec::new();
    for worktree in git.worktree_list().map_err(FolderError::Git)? {
        if worktree.bare {
            continue;
        }
        let Some(admin_dir) = &worktree.admin_dir else {
            continue;
        };
        if let Some(record) = read_folder_record(admin_dir)? {
            folders.push((worktree, record));
        }
    }
    Ok(folders)
}
