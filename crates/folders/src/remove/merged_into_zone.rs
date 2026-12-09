//! Whether a branch not contained in its zone is joined all the same, read from git's merge of its tip into the zone
//! tip (SPEC-folders WO-folders-5 "Joined").
//! No unit test: it runs git. joined_by_merge_tests covers the decision as data; tests/folders/removal_receipts.rs
//! covers, in a throwaway repository, a rewritten zone whose later commit replaced the request's receipt (joined,
//! present and gone), one that rewrote a request line, and a request holding a file the zone lacks (both NotJoined).

use std::path::Path;

use gitio::{Git, MergeTreeOutcome, Oid};

use super::joined_by_merge::joined_by_merge;
use crate::make::FolderError;

/// Merges `tip` into `zone_tip` with git's merge (merge attributes from `zone_tip`), from the base the request's own
/// commits start at, as join reads its replay range (SPEC-join WO-join-2): the later of `record_base` and
/// merge_base(`zone_tip`, `tip`), or that merge base alone when `record_base` is not an ancestor of `tip`. No merge
/// base: false. Then joined_by_merge on the merge's conflicted paths and the paths where its tree differs from
/// `zone_tip`'s, against `receipts`. The merge writes tree objects only; nothing names them, and no remembered
/// resolution is read. git's errors are Git.
pub(crate) fn merged_into_zone(
    git: &Git,
    record_base: &Oid,
    zone_tip: &Oid,
    tip: &Oid,
    receipts: &dyn Fn(&Path) -> bool,
) -> Result<bool, FolderError> {
    let Some(mb) = git.merge_base(zone_tip, tip).map_err(FolderError::Git)? else {
        return Ok(false);
    };
    // On a request's own line one of the two is an ancestor of the other, so the later is the descendant.
    let base = if git.is_ancestor(record_base, tip).map_err(FolderError::Git)?
        && !git.is_ancestor(record_base, &mb).map_err(FolderError::Git)?
    {
        record_base.clone()
    } else {
        mb
    };
    let (tree, conflicted) = match git.merge_tree(zone_tip, Some(&base), zone_tip, tip).map_err(FolderError::Git)? {
        MergeTreeOutcome::Clean(tree) => (tree, Vec::new()),
        MergeTreeOutcome::Conflicted { tree, files } => (tree, files),
    };
    let differing = git.changed_files(zone_tip, &tree).map_err(FolderError::Git)?;
    Ok(joined_by_merge(&conflicted, &differing, receipts))
}
