//! follow_zone_folders: the zone folders a restore brings to the restored values of the zone refs it moved.
//! Shell API: run_restore calls it after oplog::restore's Done or Repeated. No sibling test: it runs git and moves
//! folders; ref_moved_on_tests covers its decision on a repeat, and the integration tests named in run_restore's
//! header (zone_folder_follows_restore_clean, _obstructed, repeat_restore_after_zone_ref_moves_on_leaves_zone_folder)
//! cover it through the binary.

use std::path::PathBuf;

use folders::Folders;
use gitio::Git;
use verbs::config::Config;
use verbs::zone_folder_move::{follow_zone_folder, zone_folder_on_branch, FollowedFolder};
use wuji_api::{GitFolder, GitRefs, LogOps};
use wuji_system::System;
use wuji_types::OpRecord;

use super::ref_moved_on;

/// follow_zone_folders' answer: each zone with what became of its followed folder, and the zone folders left alone.
type ZoneFolders = (Vec<(String, Result<FollowedFolder, String>)>, Vec<PathBuf>);

pub(crate) fn follow_zone_folders<L: LogOps>(
    git: &Git,
    log: &L,
    config: &Config,
    record: &OpRecord,
    repeated: bool,
) -> ZoneFolders {
    let folders = Folders::new(git, log, &System);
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
        } else if let Some(result) = follow_zone_folder(git, log, &folders, &System, config, zone) {
            followed.push((zone.to_string(), result));
        }
    }
    (followed, left)
}
