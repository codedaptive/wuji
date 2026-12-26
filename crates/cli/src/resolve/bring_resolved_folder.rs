use std::path::Path;

use gitio::Git;
use wuji_api::{GitFolder, GitObjects};
use wuji_types::{FolderMoveOutcome, GitError, IndexTreeError, Oid};

use super::{IndexAt, ResolvedFolder};
use verbs::zone_folder_move::{FolderRefusal, ZoneFolderOutcome};

pub fn bring_resolved_folder(
    git: &Git,
    folder: &Path,
    folder_tree: &Oid,
    old: &Oid,
    new: &Oid,
    receipts: &dyn Fn(&Path) -> bool,
) -> Result<ResolvedFolder, GitError> {
    let failed = |error: GitError, why: String, index_at: IndexAt| {
        if error.is_no_folder() == Some(folder) {
            return Err(error);
        }
        Ok(ResolvedFolder::Failed { folder: folder.to_path_buf(), why, index_at })
    };
    let ended = ResolvedFolder::Ended;
    let index_tree = match git.index_tree(folder) {
        Ok(tree) => tree,
        Err(IndexTreeError::Unmerged { paths }) => {
            let why = FolderRefusal::Unmerged(paths);
            return Ok(ended(ZoneFolderOutcome::Refused { folder: folder.to_path_buf(), why }));
        }
        Err(IndexTreeError::Git(error)) => {
            return failed(error, "git could not read its index".to_string(), IndexAt::AsFirstRunLeft);
        }
    };
    let new_tree = match git.commit_info(new) {
        Ok(info) => info.tree,
        Err(error) => return failed(error, format!("git could not read commit {new}"), IndexAt::AsFirstRunLeft),
    };
    if index_tree == new_tree {
        return Ok(ended(ZoneFolderOutcome::AtTip { folder: folder.to_path_buf() }));
    }
    if let Err(error) = git.set_index(folder, folder_tree) {
        let why = format!("git could not set its index to the resolved tree {folder_tree}");
        return failed(error, why, IndexAt::AsFirstRunLeft);
    }
    let not_moved = match git.folder_move_with_receipts(folder, folder_tree, &new_tree, receipts) {
        Ok(FolderMoveOutcome::Moved) => return Ok(ended(ZoneFolderOutcome::Moved { folder: folder.to_path_buf() })),
        Ok(FolderMoveOutcome::Refused(paths)) => {
            ended(ZoneFolderOutcome::Refused { folder: folder.to_path_buf(), why: FolderRefusal::InTheWay(paths) })
        }
        Err(error) => failed(error, "git could not move its files and index".to_string(), IndexAt::OldTip)?,
    };
    match git.set_index(folder, old) {
        Ok(()) => Ok(not_moved),
        Err(error) => {
            let why = format!("git could not set its index back to the zone's old tip {old}");
            failed(error, why, IndexAt::FolderTree)
        }
    }
}
