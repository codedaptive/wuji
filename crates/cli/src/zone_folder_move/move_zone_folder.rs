//! move_zone_folder: one zone folder's index and files moved from the commit it stands on to a target commit: its
//! zone branch's tip, or the partner merge `ccwuji folder refresh --with` puts it on, overwriting the config's
//! receipts in the way.
//! No sibling test: it runs git on a real folder; find_zone_old_tests covers its decision. bring_zone_folder's and
//! run_folder_refresh's integration tests cover it through the binary.

use std::path::Path;

use gitio::Git;
use wuji_types::{FolderMoveOutcome, IndexTreeError, Oid};

use super::{find_zone_old, FolderRefusal, ZoneFolderOutcome, ZoneOld};
use crate::config::{with_receipts, Config};

/// `folder`'s index's tree is read (unmerged entries refuse it), then `target`'s tree. An index at the target's tree
/// is AtTip. Else find_zone_old over `values`, the commits the folder may stand on (zone_values, plus the partner
/// merge its record names when the caller brings it back from one), reading each value's tree with commit_info and
/// passing over one it cannot read: NoMatch is refused (NoZoneCommit); From(a value) moves the folder from that
/// value's tree, which is the index's tree, to the target's tree (folder_move_with_receipts with `config`'s receipts:
/// an untracked file in the way that a receipt pattern matches is overwritten), refused when git names paths in the
/// way that are not receipts. It moves the files and index only, never HEAD. Any git failure is Failed with its why in
/// the cli's words.
pub fn move_zone_folder(git: &Git, config: &Config, folder: &Path, values: &[Oid], target: &Oid) -> ZoneFolderOutcome {
    let failed = |why: String| ZoneFolderOutcome::Failed { folder: folder.to_path_buf(), why };
    let refused = |why: FolderRefusal| ZoneFolderOutcome::Refused { folder: folder.to_path_buf(), why };
    let index_tree = match git.index_tree(folder) {
        Ok(tree) => tree,
        Err(IndexTreeError::Unmerged { paths }) => return refused(FolderRefusal::Unmerged(paths)),
        Err(IndexTreeError::Git(_)) => return failed("git could not read its index".to_string()),
    };
    let Ok(target_tree) = git.commit_info(target).map(|info| info.tree) else {
        return failed(format!("git could not read commit {target}"));
    };
    let tree_of = |value: &Oid| git.commit_info(value).ok().map(|info| info.tree);
    match find_zone_old(&index_tree, &target_tree, values, tree_of) {
        ZoneOld::AtTip => ZoneFolderOutcome::AtTip { folder: folder.to_path_buf() },
        ZoneOld::NoMatch => refused(FolderRefusal::NoZoneCommit),
        // The value found has the index's tree, so the move is from index_tree.
        ZoneOld::From(_) => match with_receipts(config, |receipts| {
            git.folder_move_with_receipts(folder, &index_tree, &target_tree, receipts.0)
        }) {
            Ok(FolderMoveOutcome::Moved) => ZoneFolderOutcome::Moved { folder: folder.to_path_buf() },
            Ok(FolderMoveOutcome::Refused(paths)) => refused(FolderRefusal::InTheWay(paths)),
            Err(_) => failed("git could not move its files and index".to_string()),
        },
    }
}
