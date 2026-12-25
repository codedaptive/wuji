use std::path::Path;

use wuji_api::{GitFolder, GitObjects};
use wuji_types::{FolderMoveOutcome, IndexTreeError, Oid};

use super::{find_zone_old, FolderRefusal, ZoneFolderOutcome, ZoneOld};
use crate::config::{with_receipts, Config};

pub fn move_zone_folder<G>(git: &G, config: &Config, folder: &Path, values: &[Oid], target: &Oid) -> ZoneFolderOutcome
where
    G: GitFolder + GitObjects + ?Sized,
{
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
        ZoneOld::From(_) => match with_receipts(config, |receipts| {
            git.folder_move_with_receipts(folder, &index_tree, &target_tree, receipts.0)
        }) {
            Ok(FolderMoveOutcome::Moved) => ZoneFolderOutcome::Moved { folder: folder.to_path_buf() },
            Ok(FolderMoveOutcome::Refused(paths)) => refused(FolderRefusal::InTheWay(paths)),
            Err(_) => failed("git could not move its files and index".to_string()),
        },
    }
}
