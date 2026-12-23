//! gone_snapshot_differs: whether a gone folder's snapshot has a tree other than its branch tip's, by comparing the
//! two commits' trees (SPEC-folders WO-folders-5 "Drop", WO-folders-8 "remove"). Used by drop (drop_request_set_aside),
//! remove (remove_folder), sweep (hold_differing, for sweep_refs) and uninit_folder_checks.
//! No unit test: it runs git; tests/folders/drop.rs covers it: a gone folder whose snapshot's tree differs (joined
//! and unjoined) and one whose tree equals the tip's, also with a snapshot commit that is not UTF-8
//! (gone_joined_drop_keeps_non_utf8_differing_snapshot, gone_joined_drop_discards_non_utf8_equal_tree_snapshot);
//! tests/folders/removal.rs and sweeps.rs cover it through remove and sweep, non-UTF-8 snapshots included
//! (sweep_holds_gone_joined_folder_with_non_utf8_snapshot); sweeps.rs also covers its Git error from a snapshot tree
//! git cannot read (sweep_holds_gone_joined_folder_with_unreadable_snapshot_tree).

use wuji_api::GitObjects;
use wuji_types::Oid;

use crate::make::FolderError;

pub(crate) fn gone_snapshot_differs<G: GitObjects + ?Sized>(git: &G, gone: bool, snap: Option<&Oid>, tip: &Oid) -> Result<bool, FolderError> {
    let Some(snap) = snap.filter(|_| gone) else {
        return Ok(false);
    };
    Ok(git.tree_of(snap).map_err(FolderError::Git)? != git.tree_of(tip).map_err(FolderError::Git)?)
}
