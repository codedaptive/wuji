use wuji_api::{FileSystem, GitFolder};
use wuji_types::Worktree;

use crate::make::{read_folder_record, FolderError};
use crate::record::FolderRecord;

pub(crate) fn listed_wuji_folders<G: GitFolder + ?Sized>(git: &G, fs: &dyn FileSystem) -> Result<Vec<(Worktree, FolderRecord)>, FolderError> {
    let mut folders = Vec::new();
    for worktree in git.worktree_list().map_err(FolderError::Git)? {
        if worktree.bare {
            continue;
        }
        let Some(admin_dir) = &worktree.admin_dir else {
            continue;
        };
        if let Some(record) = read_folder_record(fs, admin_dir)? {
            folders.push((worktree, record));
        }
    }
    Ok(folders)
}
