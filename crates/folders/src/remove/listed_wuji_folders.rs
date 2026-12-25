use wuji_api::{FileSystem, GitFolder};
use wuji_types::{FolderError, Worktree};

use super::ListedRecord;
use crate::make::{read_checkout_record, read_folder_record};

pub(crate) fn listed_wuji_folders<G: GitFolder + ?Sized>(
    git: &G, fs: &dyn FileSystem,
) -> Result<Vec<(Worktree, ListedRecord)>, FolderError> {
    let mut folders = Vec::new();
    for worktree in git.worktree_list().map_err(FolderError::Git)? {
        if worktree.bare {
            continue;
        }
        let Some(admin_dir) = &worktree.admin_dir else {
            continue;
        };
        let record = match read_folder_record(fs, admin_dir)? {
            Some(record) => Some(ListedRecord::Folder(record)),
            None => read_checkout_record(fs, admin_dir)?.map(ListedRecord::Checkout),
        };
        if let Some(record) = record {
            folders.push((worktree, record));
        }
    }
    Ok(folders)
}
