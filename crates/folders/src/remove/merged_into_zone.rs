use std::path::Path;

use wuji_api::GitHistory;
use wuji_types::{MergeTreeOutcome, Oid};

use super::joined_by_merge::joined_by_merge;
use super::own_commits_base::own_commits_base;
use crate::make::FolderError;

pub(crate) fn merged_into_zone<G: GitHistory + ?Sized>(
    git: &G,
    record_base: &Oid,
    zone_tip: &Oid,
    tip: &Oid,
    receipts: &dyn Fn(&Path) -> bool,
) -> Result<bool, FolderError> {
    let Some(base) = own_commits_base(git, record_base, zone_tip, tip)? else {
        return Ok(false);
    };
    let (tree, conflicted) = match git.merge_tree(zone_tip, Some(&base), zone_tip, tip).map_err(FolderError::Git)? {
        MergeTreeOutcome::Clean(tree) => (tree, Vec::new()),
        MergeTreeOutcome::Conflicted { tree, files } => (tree, files),
    };
    let differing = git.changed_files(zone_tip, &tree).map_err(FolderError::Git)?;
    Ok(joined_by_merge(&conflicted, &differing, receipts))
}
