//! move_restored_folders: step 6 of `ccwuji restore`: each folder that needs it is moved with its restored ref.
//! No unit test: it moves real folders through move_folder_with_config; restore_move_refusal_report_tests
//! and restore_move_refused_tests cover what a refused move reports. The integration tests are to cover, with the
//! ccwuji binary as a child process in a throwaway repository (tests running real git set GIT_CONFIG_GLOBAL=/dev/null
//! and GIT_CONFIG_NOSYSTEM=1):
//! - a request folder on req/<z>/<r> is moved to the restored tip.
//!   The integration test crates/cli/tests/log_restore_runs/run_restore_repeat_tests.rs covers a kill between
//!   oplog::restore and the folder move finished by a plain repeat (Repeated, then the move), and a repeat after a
//!   later restore leaving the folder and its ref.

use std::path::PathBuf;
use std::time::Duration;

use gitio::Git;
use oplog::OpRecord;

use super::{restore_move_refusal_report, restore_move_refused, FolderOnRef};
use crate::config::Config;
use crate::folder::move_folder_with_config;
use crate::report::Report;

pub fn move_restored_folders(
    git: &Git,
    config: &Config,
    needing: &[&FolderOnRef],
    op_id: &str,
    record: &OpRecord,
    actor: &str,
    folders_wait: Duration,
) -> Result<Vec<PathBuf>, Report> {
    let mut moved = Vec::new();
    for folder in needing {
        let Some(m) = record.moves.iter().find(|m| m.refname == folder.refname) else {
            continue;
        };
        let Some(old) = &m.old else {
            return Err(restore_move_refusal_report(
                op_id,
                &moved,
                &folder.path,
                &folder.refname,
                "its ref did not exist before the restore, so there is no tip to move it from",
                None,
            ));
        };
        move_folder_with_config(git, config, &folder.path, old, &m.new, None, actor, folders_wait)
            .map_err(|error| restore_move_refused(op_id, &moved, &folder.path, &folder.refname, &error))?;
        moved.push(folder.path.clone());
    }
    Ok(moved)
}
