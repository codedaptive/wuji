//! Whether each attempt of a request is saved, the list folders' keep_set_aside and drop_attempts_set_aside take.
//! No sibling test: it reads refs, worktrees and folder trees with git. The integration tests
//! crates/cli/tests/folder_runs/run_folder_keep_tests.rs (saved attempts kept, an unsaved attempt folder refused, keep
//! over a folderless attempt with or without a differing snapshot goes ahead) and run_folder_drop_tests.rs (saved
//! attempts dropped; a folderless attempt with no snapshot, or one whose snapshot differs, dropped, any snapshot
//! kept) cover it through the binary.
//! Integration tests to write (not written here): a file the snapshot cap refuses in an attempt folder
//! counts as unsaved (cli with snapshot's folder_saved_state).

use folders::attempts::attempts_of;
use gitio::{Git, GitError};
use snapshot::{folder_saved_state, SnapshotTarget};

use super::attempt_snapshot_failure;
use crate::config::SnapshotSettings;
use crate::report::{failure_report, Report};

const VERB: &str = "folder";

/// (k, saved) for every attempt of `request` in `zone`, in k order: every branch under git's `refs/heads/` is listed
/// and folders' attempts_of picks the request's try branches and their worktrees, so the cli holds no copy of
/// folders' try-branch naming. An attempt with a folder is saved when snapshot's folder_saved_state on that folder,
/// against its trysnap ref (attempt Some(k)), says saved and no file was refused by the cap. A try branch with no
/// folder is saved, its trysnap ref and trees not read: its files are already gone, so it is never unsaved (SPEC-cli
/// 05 keep, ADR 0084). A git failure is failure_report; a snapshot error is attempt_snapshot_failure's report for the
/// attempt's branch.
pub fn attempts_saved(
    git: &Git,
    zone: &str,
    request: &str,
    settings: &SnapshotSettings,
    actor: &str,
) -> Result<Vec<(u32, bool)>, Report> {
    let git_failed = |error: GitError| failure_report(VERB, &error.to_string());
    let refs = git.list_refs("refs/heads/").map_err(git_failed)?;
    let worktrees = git.worktree_list().map_err(git_failed)?;
    attempts_of(zone, request, &refs, &worktrees)
        .into_iter()
        .map(|attempt| {
            let saved = match &attempt.folder {
                Some(folder) => {
                    let target = SnapshotTarget {
                        zone: zone.to_string(),
                        request: request.to_string(),
                        attempt: Some(attempt.k),
                        actor: actor.to_string(),
                    };
                    let state = folder_saved_state(folder, &target, &settings.excludes, settings.cap_bytes)
                        .map_err(|error| attempt_snapshot_failure(VERB, &attempt.branch, error))?;
                    state.saved && state.refused.is_empty()
                }
                None => true,
            };
            Ok((attempt.k, saved))
        })
        .collect()
}
