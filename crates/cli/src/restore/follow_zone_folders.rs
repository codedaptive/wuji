//! follow_zone_folders: the zone folders a restore brings to the restored values of the zone refs it moved.
//! Shell API: run_restore calls it after oplog::restore's Done or Repeated. No sibling test: it runs git and moves
//! folders; ref_moved_on_tests covers its decision on a repeat, and the integration tests named in run_restore's
//! header (zone_folder_follows_restore_clean, _obstructed, repeat_restore_after_zone_ref_moves_on_leaves_zone_folder)
//! cover it through the binary.

use std::path::{Path, PathBuf};

use gitio::Git;
use wuji_types::OpRecord;

use super::ref_moved_on;
use crate::config::Config;
use crate::zone_folder_move::{follow_zone_folder, zone_folder_on_branch, FollowedFolder};

/// follow_zone_folders' answer: each zone with what became of its followed folder, and the zone folders left alone.
type ZoneFolders = (Vec<(String, Result<FollowedFolder, String>)>, Vec<PathBuf>);

/// For each move of refs/heads/zone/<z> in the record, in its order: on a repeat whose zone ref no longer holds the
/// move's new value (ref_moved_on), a later mover has moved it on, so the folder git lists on that branch
/// (zone_folder_on_branch; none, or a folder that does not exist, nothing) is left alone and not followed; otherwise
/// the zone with follow_zone_folder's answer with `config`, when it gives one. oplog::restore has already moved the
/// refs, so a git failure never fails the restore: a ref git cannot read, or a worktree list it cannot give on the
/// moved-on path, is that zone's Err, which restore_report names with its next.
pub(crate) fn follow_zone_folders(
    git: &Git,
    config: &Config,
    common: &Path,
    record: &OpRecord,
    repeated: bool,
) -> ZoneFolders {
    let (mut followed, mut left) = (Vec::new(), Vec::new());
    for m in &record.moves {
        let Some(zone) = m.refname.strip_prefix("refs/heads/zone/") else {
            continue;
        };
        let Ok(current) = git.read_ref(&m.refname) else {
            followed.push((zone.to_string(), Err(format!("git could not read {}", m.refname))));
            continue;
        };
        if ref_moved_on(repeated, current.as_ref(), &m.new) {
            match git.worktree_list() {
                Ok(worktrees) => left.extend(zone_folder_on_branch(&worktrees, zone).filter(|folder| folder.exists())),
                Err(_) => {
                    followed.push((zone.to_string(), Err("git could not list the repository's worktrees".to_string())))
                }
            }
        } else if let Some(result) = follow_zone_folder(git, config, common, zone) {
            followed.push((zone.to_string(), result));
        }
    }
    (followed, left)
}
