//! follow_zone_folder: after a verb's op moved refs/heads/zone/<zone>, the folder git lists on that branch brought to
//! its new tip or left on its partner merge (bring_or_leave), under the lock the verb holds; called by join and
//! restore, which say what became of it through followed_folder_note.
//! No sibling test: it runs git and reads the folder's record and the op log; zone_folder_on_branch_tests covers which
//! folder it takes. The integration tests crates/cli/tests/save_join_runs/joins.rs (zone_folder_follows_*) and
//! crates/cli/tests/log_restore_runs/run_restore_tests.rs (zone_folder_follows_restore_*) cover it with the ccwuji
//! binary.

use std::path::Path;

use gitio::Git;
use oplog::read_op_log;

use super::{bring_or_leave, zone_folder_on_branch, FollowedFolder, ZoneFolderOutcome};
use crate::config::Config;

/// None when no live folder is on the zone branch, or the folder on it is gone (bring_or_leave's NoFolder).
/// Some(Err) when git cannot list the worktrees, so no folder can be named. Otherwise bring_or_leave's answer with
/// `config`, which reads the op log only for a folder not on a partner merge (an op log that cannot be read is the
/// folder's Failed).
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
    match bring_or_leave(git, config, || read_op_log(common).ok().map(|log| log.records), zone, &folder) {
        FollowedFolder::Brought(ZoneFolderOutcome::NoFolder) => None,
        followed => Some(Ok(followed)),
    }
}
