use wuji_api::{FileSystem, FoldersOps, GitFolder, GitObjects, GitRefs, GitRepo, LogOps};

use super::{bring_or_leave, zone_folder_on_branch, FollowedFolder, ZoneFolderOutcome};
use crate::config::Config;

pub fn follow_zone_folder<G, L, F>(
    git: &G,
    log: &L,
    folders: &F,
    fs: &dyn FileSystem,
    config: &Config,
    zone: &str,
) -> Option<Result<FollowedFolder, String>>
where
    G: GitFolder + GitObjects + GitRefs + GitRepo + ?Sized,
    L: LogOps,
    F: FoldersOps + ?Sized,
{
    let Ok(worktrees) = git.worktree_list() else {
        return Some(Err("git could not list the repository's worktrees".to_string()));
    };
    let folder = zone_folder_on_branch(&worktrees, zone)?;
    let records = || {
        log.read_marked_log().ok().map(|read| {
            read.records.into_iter().filter(|marked| !marked.is_remote_marked()).map(|marked| marked.record).collect::<Vec<_>>()
        })
    };
    match bring_or_leave(git, folders, fs, config, records, zone, &folder) {
        FollowedFolder::Brought(ZoneFolderOutcome::NoFolder) => None,
        followed => Some(Ok(followed)),
    }
}
