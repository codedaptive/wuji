use std::path::{Path, PathBuf};

use gitio::Git;
use wuji_api::{GitRepo, LogOps};
use wuji_system::System;

use super::{common_dir_refusal, hook_step_report, refs_outcome_report};
use crate::with_op_log;
use verbs::report::{rename_error_report, Report};

/// The tool moves these refs, whatever the verb, before any folder or actor is read: the op's actor is always
/// `ccwuji` (SPEC-oplog "The rename's move", step 3; SPEC-cli 01 Actor), so an agent's undo never picks it.
const RENAME_ACTOR: &str = "ccwuji";

pub(crate) fn move_old_state(verb: &str, cwd: &Path) -> Result<Vec<PathBuf>, Report> {
    let git = Git::new(cwd);
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(e) => return common_dir_refusal(verb, cwd, e).map_or(Ok(Vec::new()), Err),
    };
    let moved = oplog_files::move_store_folder(&common).map_err(|e| rename_error_report(verb, &e))?;
    land::rewrite_old_guard_hooks(&git, &System).map_err(|e| hook_step_report(verb, &e))?;
    let refs = with_op_log(&git, &common, |log| log.move_old_refs(RENAME_ACTOR))
        .map_err(|e| rename_error_report(verb, &e))?;
    match refs_outcome_report(verb, &refs) {
        Some(report) => Err(report),
        None => Ok(moved.left_old),
    }
}
