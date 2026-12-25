use std::path::Path;

use gitio::Git;

use super::{bring_or_leave, zone_folder_on_branch, FollowedFolder, ZoneFolderOutcome};
use crate::config::Config;

pub fn follow_zone_folder(
    git: &Git,
    config: &Config,
    common: &Path,
    zone: &str,
) -> Option<Result<FollowedFolder, String>> {
    let Ok(worktrees) = git.worktree_list() else {
        return Some(Err("git could not list the repository's worktrees".to_string()));
    };
    let folder = zone_folder_on_branch(&worktrees, zone)?;
    match bring_or_leave(git, config, || crate::read_local_op_log(common).ok(), zone, &folder) {
        FollowedFolder::Brought(ZoneFolderOutcome::NoFolder) => None,
        followed => Some(Ok(followed)),
    }
}
