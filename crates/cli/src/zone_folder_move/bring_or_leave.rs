use wuji_system::System;
use std::path::Path;

use folders::make::read_zone_merge;
use gitio::Git;
use wuji_types::OpRecord;

use super::{bring_zone_folder, FollowedFolder, ZoneFolderOutcome};
use crate::config::Config;

pub fn bring_or_leave<R: AsRef<[OpRecord]>>(
    git: &Git,
    config: &Config,
    records: impl FnOnce() -> Option<R>,
    zone: &str,
    folder: &Path,
) -> FollowedFolder {
    let failed = |why: &str| ZoneFolderOutcome::Failed { folder: folder.to_path_buf(), why: why.to_string() };
    let outcome = match git.git_dir(folder).map(|git_dir| read_zone_merge(&System, &git_dir)) {
        Err(_) => failed("git could not find its git dir"),
        Ok(Ok(Some(_))) => return FollowedFolder::OnMerge(folder.to_path_buf()),
        Ok(Ok(None)) => match records() {
            Some(records) => bring_zone_folder(git, config, records.as_ref(), zone, folder),
            None => failed("the op log could not be read"),
        },
        Ok(Err(_)) => failed("its folder record cannot be read"),
    };
    match outcome {
        ZoneFolderOutcome::Failed { .. } if !folder.exists() => FollowedFolder::Brought(ZoneFolderOutcome::NoFolder),
        outcome => FollowedFolder::Brought(outcome),
    }
}
