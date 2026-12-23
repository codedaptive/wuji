use std::path::PathBuf;

use wuji_api::{FileSystem, GitFolder};

use crate::make::{read_record_and_partners, FolderError};
use crate::record::FolderKind;

pub(crate) fn partner_holders<G: GitFolder + ?Sized>(git: &G, fs: &dyn FileSystem, zone: &str, request: &str) -> Result<Vec<PathBuf>, FolderError> {
    let mut holders = Vec::new();
    for worktree in git.worktree_list().map_err(FolderError::Git)? {
        let (false, Some(admin_dir)) = (worktree.bare, &worktree.admin_dir) else {
            continue;
        };
        let Some(read) = read_record_and_partners(fs, admin_dir)? else {
            continue;
        };
        let names = read
            .partners
            .iter()
            .any(|p| p.zone == zone && p.request.as_deref() == Some(request));
        if read.record.kind == FolderKind::Request && names {
            holders.push(worktree.path);
        }
    }
    Ok(holders)
}
