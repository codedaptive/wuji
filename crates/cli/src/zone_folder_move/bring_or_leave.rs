//! bring_or_leave: a present zone folder after its zone branch moved, brought to the tip (bring_zone_folder) or, on
//! a partner merge, left where it is. Called by run_after_publish's zone_folder and by follow_zone_folder for join
//! and restore.
//! No sibling test: it runs git and reads the folder's record. The integration tests
//! crates/cli/tests/across_kits/after_publish/, crates/cli/tests/save_join_runs/joins.rs (zone_folder_follows_*) and
//! crates/cli/tests/log_restore_runs/run_restore_tests.rs (zone_folder_follows_restore_*) cover it with the ccwuji
//! binary.

use std::path::Path;

use folders::make::read_zone_merge;
use gitio::Git;
use oplog::OpRecord;

use super::{bring_zone_folder, FollowedFolder, ZoneFolderOutcome};
use crate::config::Config;

/// OnMerge(`folder`) when its record (folders' read_zone_merge) names a partner merge, decided before `records` is
/// called, so a folder on a partner merge is left even when the op log cannot be read; else the folder brought to the
/// tip of refs/heads/zone/<zone> with `config` over the op records `records` gives (None, the op log cannot be read:
/// Failed). A git dir or record that cannot be read is the folder's Failed. Any Failed while `folder` does not exist is
/// Brought(NoFolder): the folder is gone, or went while it was read.
pub fn bring_or_leave<R: AsRef<[OpRecord]>>(
    git: &Git,
    config: &Config,
    records: impl FnOnce() -> Option<R>,
    zone: &str,
    folder: &Path,
) -> FollowedFolder {
    let failed = |why: &str| ZoneFolderOutcome::Failed { folder: folder.to_path_buf(), why: why.to_string() };
    let outcome = match git.git_dir(folder).map(|git_dir| read_zone_merge(&git_dir)) {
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
