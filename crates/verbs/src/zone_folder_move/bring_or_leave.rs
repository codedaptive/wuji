use std::path::Path;

use wuji_api::{FileSystem, FoldersOps, GitFolder, GitObjects, GitRefs, GitRepo};
use wuji_types::OpRecord;

use super::{bring_zone_folder, FollowedFolder, ZoneFolderOutcome};
use crate::config::Config;

pub fn bring_or_leave<G, F, R>(
    git: &G,
    folders: &F,
    fs: &dyn FileSystem,
    config: &Config,
    records: impl FnOnce() -> Option<R>,
    zone: &str,
    folder: &Path,
) -> FollowedFolder
where
    G: GitFolder + GitObjects + GitRefs + GitRepo + ?Sized,
    F: FoldersOps + ?Sized,
    R: AsRef<[OpRecord]>,
{
    let failed = |why: &str| ZoneFolderOutcome::Failed { folder: folder.to_path_buf(), why: why.to_string() };
    let outcome = match git.git_dir(folder).map(|git_dir| folders.read_zone_merge(&git_dir)) {
        Err(_) => failed("git could not find its git dir"),
        Ok(Ok(Some(_))) => return FollowedFolder::OnMerge(folder.to_path_buf()),
        Ok(Ok(None)) => match records() {
            Some(records) => bring_zone_folder(git, config, records.as_ref(), zone, folder),
            None => failed("the op log could not be read"),
        },
        Ok(Err(_)) => failed("its folder record cannot be read"),
    };
    match outcome {
        ZoneFolderOutcome::Failed { .. } if !matches!(fs.entry(folder), Ok(Some(_))) => {
            FollowedFolder::Brought(ZoneFolderOutcome::NoFolder)
        }
        outcome => FollowedFolder::Brought(outcome),
    }
}
