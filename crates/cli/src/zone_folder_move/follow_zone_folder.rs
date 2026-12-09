//! follow_zone_folder: after a verb's op moved refs/heads/zone/<zone>, the folder git lists on that branch brought to
//! its new tip by after-publish's move (bring_zone_folder), under the lock the verb holds; called by join and restore.
//! A folder on a partner merge is left where it is: its plain refresh brings it. A folder that is gone, or goes while
//! it is read, is skipped, never an error: any failure on it while its path does not exist answers None.
//! No sibling test: it runs git and reads the folder's record and the op log; zone_folder_on_branch_tests covers which
//! folder it takes. The integration tests crates/cli/tests/save_join_runs/joins.rs (zone_folder_follows_*) and
//! crates/cli/tests/log_restore_runs/run_restore_tests.rs (zone_folder_follows_restore_*) cover it with the ccwuji
//! binary.

use std::path::{Path, PathBuf};

use folders::make::read_zone_merge;
use gitio::Git;
use oplog::read_op_log;

use super::{bring_zone_folder, zone_folder_on_branch, ZoneFolderOutcome};

/// None when no live folder is on the zone branch, when it is on a partner merge, or when it is gone; otherwise its
/// outcome. A worktree list git cannot give is Failed for the folder on the branch, named as such.
pub fn follow_zone_folder(git: &Git, common: &Path, zone: &str) -> Option<ZoneFolderOutcome> {
    let Ok(worktrees) = git.worktree_list() else {
        return Some(ZoneFolderOutcome::Failed {
            folder: PathBuf::from(format!("(the folder on refs/heads/zone/{zone})")),
            why: "git could not list the repository's worktrees".to_string(),
        });
    };
    let folder = zone_folder_on_branch(&worktrees, zone)?;
    let outcome = bring_unless_on_merge(git, common, zone, &folder)?;
    match outcome {
        ZoneFolderOutcome::Failed { .. } if !folder.exists() => None,
        outcome => Some(outcome),
    }
}

/// The folder brought to the tip, None when its record names a partner merge; a git dir, record or op log that
/// cannot be read is Failed for it.
fn bring_unless_on_merge(git: &Git, common: &Path, zone: &str, folder: &Path) -> Option<ZoneFolderOutcome> {
    let failed = |why: &str| Some(ZoneFolderOutcome::Failed { folder: folder.to_path_buf(), why: why.to_string() });
    let Ok(git_dir) = git.git_dir(folder) else {
        return failed("git could not find its git dir");
    };
    match read_zone_merge(&git_dir) {
        Ok(Some(_)) => return None,
        Ok(None) => {}
        Err(_) => return failed("its folder record cannot be read"),
    }
    let Ok(log) = read_op_log(common) else {
        return failed("the op log could not be read");
    };
    Some(bring_zone_folder(git, &log.records, zone, folder))
}
