//! gone_snapshot_differs: whether a gone folder's snapshot has a tree other than its branch tip's, by comparing the
//! two commits' trees (SPEC-folders WO-folders-5 "Drop", WO-folders-8 "remove"). Used by drop (drop_request_set_aside),
//! remove (remove_folder), sweep (hold_differing, for sweep_refs) and uninit_folder_checks.
//! No unit test: it runs git; tests/folders/drop.rs covers it: a gone folder whose snapshot's tree differs (joined
//! and unjoined) and one whose tree equals the tip's, also with a snapshot commit that is not UTF-8
//! (gone_joined_drop_keeps_non_utf8_differing_snapshot, gone_joined_drop_discards_non_utf8_equal_tree_snapshot);
//! tests/folders/removal.rs and sweeps.rs cover it through remove and sweep, non-UTF-8 snapshots included
//! (sweep_holds_gone_joined_folder_with_non_utf8_snapshot); sweeps.rs also covers its Git error from a snapshot tree
//! git cannot read (sweep_holds_gone_joined_folder_with_unreadable_snapshot_tree).

use gitio::{Git, Oid};

use crate::make::FolderError;

/// True when the folder is `gone`, has a snapshot ref at `snap`, and that commit's tree differs from the tree of
/// `tip`: the snapshot may hold work the branch does not. False, with no git run, for a present folder or one with no
/// snapshot ref. Both trees are read with Git::tree_of, which reads no message, author or committer, so a commit that
/// is not UTF-8 compares by its tree like any other; a tree git cannot read is that Git error, as FolderError::Git.
pub(crate) fn gone_snapshot_differs(git: &Git, gone: bool, snap: Option<&Oid>, tip: &Oid) -> Result<bool, FolderError> {
    let Some(snap) = snap.filter(|_| gone) else {
        return Ok(false);
    };
    Ok(git.tree_of(snap).map_err(FolderError::Git)? != git.tree_of(tip).map_err(FolderError::Git)?)
}
