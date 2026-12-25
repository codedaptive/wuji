use std::path::PathBuf;

use wuji_api::{FileSystem, GitFolder};
use wuji_types::{FolderError, ListedRecord};

use crate::make::read_listed_record;

pub(crate) fn wuji_folders<G: GitFolder + ?Sized>(
    git: &G, fs: &dyn FileSystem, with_prunable: bool,
) -> Result<Vec<(PathBuf, ListedRecord, Option<u64>, bool)>, FolderError> {
    let mut folders = Vec::new();
    for worktree in git.worktree_list().map_err(FolderError::Git)? {
        if worktree.bare || (worktree.prunable && !with_prunable) {
            continue;
        }
        let Some(admin_dir) = &worktree.admin_dir else {
            continue;
        };
        if let Some((record, volume)) = read_listed_record(fs, admin_dir)? {
            folders.push((worktree.path, record, volume, worktree.prunable));
        }
    }
    Ok(folders)
}
