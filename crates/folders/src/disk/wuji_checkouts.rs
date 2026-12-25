use std::path::PathBuf;

use wuji_api::{FileSystem, GitFolder};
use wuji_types::FolderError;

use crate::make::read_checkout_read;
use crate::record::CheckoutRead;

pub(crate) fn wuji_checkouts<G: GitFolder + ?Sized>(
    git: &G, fs: &dyn FileSystem, with_prunable: bool,
) -> Result<Vec<(PathBuf, CheckoutRead, bool)>, FolderError> {
    let mut checkouts = Vec::new();
    for tree in git.worktree_list().map_err(FolderError::Git)? {
        if tree.bare || (tree.prunable && !with_prunable) {
            continue;
        }
        let Some(admin_dir) = tree.admin_dir else {
            continue;
        };
        if let Some(read) = read_checkout_read(fs, &admin_dir)? {
            checkouts.push((tree.path, read, tree.prunable));
        }
    }
    Ok(checkouts)
}
