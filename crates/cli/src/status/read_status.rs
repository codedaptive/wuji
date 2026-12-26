//! read_status: what `ccwuji status` reports about a request or attempt folder, read without changing anything; a
//! request folder's base and partners are read beside it by read_base_status.
//! An attempt folder's progress is read from its own try branch and snapshot by read_progress; its
//! overlaps stay the request's.
//! Shell API: run_status calls it.
//! No unit test: it runs git and reads the folder's files; status_next_tests, status_outcome_tests,
//! status_lines_tests, status_fields_tests, is_joined_tests and move_stalled_tests cover the decisions made from
//! what it reads, and status_report_tests the report, in both rendered forms.
//! The integration tests crates/cli/tests/status_need_runs/{status,need,status_joined_tests}.rs cover, with the
//! ccwuji binary as a child process in a request folder made by the landing verbs in a throwaway repository (tests
//! running real git set GIT_CONFIG_GLOBAL=/dev/null and GIT_CONFIG_NOSYSTEM=1):
//! - an unsaved edit gives next ccwuji save;
//! - a real paused join gives its paused commit and files, next ccwuji resolve;
//! - an over-cap new file is listed with the cap;
//! - untracked files under `node_modules` and `target` folders are listed as left out of the snapshot while the
//!   folder still reads saved (status.rs, status_reports_paths_left_out_of_the_snapshot);
//! - an edited tracked file under `target` is listed as left out and changed while the folder still reads saved,
//!   "everything else is saved", next ccwuji join (status.rs,
//!   status_reports_edited_tracked_path_left_out_of_snapshot);
//! - a needed path outside the work order is listed as a gap;
//! - work snapshotted after a join but never saved to the request branch is neither saved nor joined, next ccwuji
//!   save (the integration test crates/cli/tests/status_need_runs/status_joined_tests.rs);
//! - status moves no ref and leaves the repository's files alone: refs, the folder's index and the op log are
//!   unchanged after it.

use gitio::Git;
use wuji_api::GitFolder;
use wuji_types::{gaps, GitError};

use crate::record_for_verb;
use super::{left_out_paths, read_overlaps, read_progress, StatusState};
use verbs::config::SnapshotSettings;
use verbs::context::FolderContext;
use verbs::report::{own_git_failure, Report};

pub fn read_status(
    folder: &FolderContext,
    settings: &SnapshotSettings,
    actor: &str,
    verb: &str,
) -> Result<StatusState, Report> {
    let (progress, zone_tip) = read_progress(folder, settings, actor, verb)?;
    let git = Git::new(&folder.toplevel);
    let record = record_for_verb(verb, folder)?;
    let failed = |error: GitError| own_git_failure(verb, &error, Some(&folder.toplevel), &error.to_string());
    let paths = git.status_paths(&folder.toplevel).map_err(failed)?;
    Ok(StatusState {
        left_out: left_out_paths(&paths, &settings.excludes),
        paths,
        overlaps: read_overlaps(
            &git,
            git.worktree_list().map_err(failed)?,
            &record.zone,
            &progress.request,
            &zone_tip,
            verb,
            &folder.toplevel,
        )?,
        gaps: gaps(record),
        ..progress
    })
}
