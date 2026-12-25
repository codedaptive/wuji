use std::path::PathBuf;

use wuji_api::{FileSystem, GitFolder};

use crate::make::read_record_and_partners;
use wuji_types::FolderError;
use crate::record::RecordRead;

pub(crate) fn wuji_folders<G: GitFolder + ?Sized>(
    git: &G, fs: &dyn FileSystem, with_prunable: bool,
) -> Result<Vec<(PathBuf, RecordRead, bool)>, FolderError> {
    let mut folders = Vec::new();
    for worktree in git.worktree_list().map_err(FolderError::Git)? {
        if worktree.bare || (worktree.prunable && !with_prunable) {
            continue;
        }
        let Some(admin_dir) = &worktree.admin_dir else {
            continue;
        };
        if let Some(read) = read_record_and_partners(fs, admin_dir)? {
            folders.push((worktree.path, read, worktree.prunable));
        }
    }
    Ok(folders)
}
