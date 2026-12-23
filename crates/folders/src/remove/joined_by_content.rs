use wuji_api::{GitHistory, GitObjects};
use wuji_types::{GitError, Oid, PatchId, TreeEntryError};

use super::joined_by_patch_ids::joined_by_patch_ids;
use super::own_commits_base::own_commits_base;
use super::same_at_paths::same_at_paths;
use crate::make::FolderError;

pub(crate) fn joined_by_content<G: GitHistory + GitObjects + ?Sized>(
    git: &G,
    record_base: &Oid,
    zone_tip: &Oid,
    tip: &Oid,
) -> Result<bool, FolderError> {
    let Some(base) = own_commits_base(git, record_base, zone_tip, tip)? else {
        return Ok(false);
    };
    let patches = |end: &Oid| -> Result<Vec<Option<PatchId>>, GitError> {
        git.rev_list(&base, end)?.iter().map(|commit| git.patch_id(commit)).collect()
    };
    if joined_by_patch_ids(&patches(tip).map_err(FolderError::Git)?, &patches(zone_tip).map_err(FolderError::Git)?) {
        return Ok(true);
    }
    let paths = git.changed_files(&base, tip).map_err(FolderError::Git)?;
    let request_tree = git.tree_of(tip).map_err(FolderError::Git)?;
    let zone_tree = git.tree_of(zone_tip).map_err(FolderError::Git)?;
    let mut pairs = Vec::with_capacity(paths.len());
    for path in paths {
        let request_entry = match git.tree_entry_typed(&request_tree, &path) {
            Ok(entry) => entry,
            Err(TreeEntryError::NotABlob { .. }) => return Ok(false),
            Err(TreeEntryError::Git(error)) => return Err(FolderError::Git(error)),
        };
        let zone_entry = match git.tree_entry_typed(&zone_tree, &path) {
            Ok(entry) => entry,
            Err(TreeEntryError::NotABlob { .. }) => return Ok(false),
            Err(TreeEntryError::Git(error)) => return Err(FolderError::Git(error)),
        };
        pairs.push((request_entry, zone_entry));
    }
    Ok(same_at_paths(&pairs))
}
