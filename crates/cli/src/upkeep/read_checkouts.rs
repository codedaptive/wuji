use std::path::PathBuf;

use folders::folder_presence;
use folders::make::read_checkout_record;
use gitio::Git;
use wuji_api::GitFolder;
use wuji_system::System;
use wuji_types::{CheckoutRecord, FolderError, Presence};

pub(crate) fn read_checkouts(git: &Git) -> Result<Vec<(PathBuf, CheckoutRecord)>, FolderError> {
    let mut checkouts = Vec::new();
    for worktree in git.worktree_list().map_err(FolderError::Git)?.into_iter().filter(|worktree| !worktree.bare) {
        let Some(admin_dir) = &worktree.admin_dir else { continue };
        let Some(record) = read_checkout_record(&System, admin_dir)? else { continue };
        if folder_presence(&System, &worktree)? == Presence::Present {
            checkouts.push((worktree.path, record));
        }
    }
    Ok(checkouts)
}
