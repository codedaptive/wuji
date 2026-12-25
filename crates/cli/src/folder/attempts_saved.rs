use folders::attempts::attempts_of;
use gitio::Git;
use snapshot::{folder_saved_state, SnapshotTarget};
use wuji_system::System;
use wuji_types::GitError;

use super::attempt_snapshot_failure;
use crate::config::SnapshotSettings;
use crate::report::{failure_report, Report};

const VERB: &str = "folder";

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
                    let state =
                        folder_saved_state(&Git::new(folder), &System, &target, &settings.excludes, settings.cap_bytes)
                            .map_err(|error| attempt_snapshot_failure(VERB, &attempt.branch, error))?;
                    state.saved && state.refused.is_empty()
                }
                None => true,
            };
            Ok((attempt.k, saved))
        })
        .collect()
}
