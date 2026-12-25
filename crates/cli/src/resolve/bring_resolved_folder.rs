//! bring_resolved_folder: a zone folder brought to its zone's new tip after a resolve in it moved the zone (SPEC-cli
//! 03, "In a zone folder": from folder_tree to the new tip, by 06's zone folder move).
//! It is 06's move (move_zone_folder's steps) from `folder_tree`, the tree of the zone's old tip with every path
//! the resolve settled, taken from the folder's files. move_zone_folder moves only from a tree some zone value has,
//! and no zone value has folder_tree; and the first run wrote the conflicted versions, markers included, into the
//! folder's index as well as its files (join's write_conflicted_files), so the index matches no zone value either.
//! So the index is set to `folder_tree` first: the folder's files at the resolved paths are that tree's, and the move
//! from it sees no edit there.
//! No sibling test: it runs git on a real folder. crates/cli/tests/across_kits/zone_pause/join_resolve.rs covers it
//! through the binary: the moved path (after the resolve that moves the zone, the folder's index is the new tip's tree
//! and `git status` is clean), and the refused path in
//! `resolve_refused_folder_move_resets_index_then_refresh_finishes`.

use std::path::Path;

use gitio::Git;
use wuji_api::{GitFolder, GitObjects};
use wuji_types::{FolderMoveOutcome, IndexTreeError, Oid};

use super::{IndexAt, ResolvedFolder};
use verbs::zone_folder_move::{FolderRefusal, ZoneFolderOutcome};

/// The folder's index tree is read (unmerged entries refuse it), then `new`'s tree. An index at the new tree is
/// AtTip, nothing changed. Otherwise the index is set to `folder_tree` (set_index keeps the files, and a sparse
/// folder's skip-worktree bits) and the folder moves from `folder_tree` to the new tree with `receipts` (an untracked
/// file in the way whose path `receipts` matches is overwritten, anything else refuses). A move git refuses (the
/// paths in the way, files that are not receipts unchanged) or fails sets the index back to `old`'s tree, the zone's
/// tip before the resolve and a zone value, so that `ccwuji folder refresh` and after-publish find the folder there;
/// the answer is the refusal or failure, the zone's move standing. If that reset fails, the answer is Failed. A Failed
/// names where the index stands: OldTip when the move failed and the reset held, FolderTree when the reset failed,
/// AsFirstRunLeft when git failed before or while setting the index to `folder_tree`. An edit outside the resolved
/// paths is not in `folder_tree`, so it is a local edit the move keeps, or one in the way. It moves the files and index
/// only, never HEAD. Any git failure is Failed with its why in the cli's words.
pub fn bring_resolved_folder(
    git: &Git,
    folder: &Path,
    folder_tree: &Oid,
    old: &Oid,
    new: &Oid,
    receipts: &dyn Fn(&Path) -> bool,
) -> ResolvedFolder {
    let failed = |why: String, index_at: IndexAt| ResolvedFolder::Failed { folder: folder.to_path_buf(), why, index_at };
    let ended = ResolvedFolder::Ended;
    let index_tree = match git.index_tree(folder) {
        Ok(tree) => tree,
        Err(IndexTreeError::Unmerged { paths }) => {
            let why = FolderRefusal::Unmerged(paths);
            return ended(ZoneFolderOutcome::Refused { folder: folder.to_path_buf(), why });
        }
        Err(IndexTreeError::Git(_)) => {
            return failed("git could not read its index".to_string(), IndexAt::AsFirstRunLeft);
        }
    };
    let Ok(new_tree) = git.commit_info(new).map(|info| info.tree) else {
        return failed(format!("git could not read commit {new}"), IndexAt::AsFirstRunLeft);
    };
    if index_tree == new_tree {
        return ended(ZoneFolderOutcome::AtTip { folder: folder.to_path_buf() });
    }
    if git.set_index(folder, folder_tree).is_err() {
        let why = format!("git could not set its index to the resolved tree {folder_tree}");
        return failed(why, IndexAt::AsFirstRunLeft);
    }
    let not_moved = match git.folder_move_with_receipts(folder, folder_tree, &new_tree, receipts) {
        Ok(FolderMoveOutcome::Moved) => return ended(ZoneFolderOutcome::Moved { folder: folder.to_path_buf() }),
        Ok(FolderMoveOutcome::Refused(paths)) => {
            ended(ZoneFolderOutcome::Refused { folder: folder.to_path_buf(), why: FolderRefusal::InTheWay(paths) })
        }
        Err(_) => failed("git could not move its files and index".to_string(), IndexAt::OldTip),
    };
    match git.set_index(folder, old) {
        Ok(()) => not_moved,
        Err(_) => failed(format!("git could not set its index back to the zone's old tip {old}"), IndexAt::FolderTree),
    }
}
