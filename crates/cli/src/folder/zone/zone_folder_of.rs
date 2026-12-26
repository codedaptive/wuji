use wuji_system::System;
use std::path::{Path, PathBuf};

use folders::make::read_folder_record;
use gitio::Git;
use wuji_api::{GitFolder, GitRepo};
use wuji_types::FolderKind;

/// The first worktree in git's order, bare and prunable ones skipped, whose folder record is a Zone record of
/// `zone`. A worktree whose git dir or record cannot be read is passed over, so one bad record never fails the
/// lookup. Err: `git could not list the repository's worktrees`, or `found no zone folder of zone {zone}` (no
/// worktree carries a readable Zone record of the zone).
pub fn zone_folder_of(git: &Git, zone: &str) -> Result<PathBuf, String> {
    git.worktree_list()
        .map_err(|_| "git could not list the repository's worktrees".to_string())?
        .into_iter()
        .filter(|worktree| !worktree.bare && !worktree.prunable)
        .find(|worktree| is_zone_folder_of(git, &worktree.path, zone))
        .map(|worktree| worktree.path)
        .ok_or_else(|| format!("found no zone folder of zone {zone}"))
}

fn is_zone_folder_of(git: &Git, path: &Path, zone: &str) -> bool {
    let Ok(git_dir) = git.git_dir(path) else {
        return false;
    };
    matches!(read_folder_record(&System, &git_dir), Ok(Some(record)) if record.kind == FolderKind::Zone && record.zone == zone)
}
