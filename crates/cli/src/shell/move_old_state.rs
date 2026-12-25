//! The rename's move (SPEC-oplog "The rename's move"): a repository laid out under the old names is moved to the
//! new ones before the verb runs, in three steps in order: the store folder and old-named files (oplog), the guard
//! hooks (land), the refs (oplog). Each step looks at its own trigger whatever the others found.
//! No unit test: it renames on disk and runs git. Its decisions are unit-tested in shell/common_dir_refusal_tests,
//! shell/rename_error_report_tests, shell/hook_step_report_tests and shell/refs_outcome_report_tests; the ZIT
//! crates/cli/tests/rename_runs covers it: the three steps in order, a run after a kill past the folder step with
//! no `mortar` on PATH, and both folders refused with nothing changed.

use std::path::{Path, PathBuf};

use gitio::Git;
use wuji_api::{GitRepo, LogOps};
use wuji_system::System;

use super::{common_dir_refusal, hook_step_report, refs_outcome_report, rename_error_report};
use crate::with_op_log;
use verbs::report::Report;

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
