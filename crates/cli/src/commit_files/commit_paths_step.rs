use std::path::PathBuf;

use verbs::report::{hooked_commit_refusal_report, Report};
use wuji_types::{CommitPathsError, CommitPathsFailure, CommitPathsOutcome, Oid};

use super::{commit_files_report, commit_paths_error_report, same_staged_report, squash_zone_next};

const VERB: &str = "commit-files";

pub(super) fn commit_paths_step(
    written: Result<CommitPathsOutcome, CommitPathsFailure>,
    zone: &str,
    tip: &Oid,
    index_at_tip: bool,
    paths: &[PathBuf],
) -> Result<Oid, (Result<Report, Report>, bool)> {
    let zone_ref = format!("refs/heads/zone/{zone}");
    Err(match written {
        Ok(CommitPathsOutcome::Committed { commit, .. }) => return Ok(commit),
        Ok(CommitPathsOutcome::Same) if index_at_tip => {
            (Ok(commit_files_report(&zone_ref, tip, None, paths, squash_zone_next(zone))), true)
        }
        Ok(CommitPathsOutcome::Same) => (Ok(same_staged_report(&zone_ref, tip, paths)), false),
        Err(CommitPathsFailure::Paths(error)) => {
            let remove_marker = !matches!(error, CommitPathsError::IndexNotSet { .. });
            (Err(commit_paths_error_report(VERB, &error)), remove_marker)
        }
        Err(CommitPathsFailure::HookRefused(refusal)) => {
            let nothing_moved =
                format!("no commit was written; {zone_ref} did not move and the folder's index is as it was");
            (Err(hooked_commit_refusal_report(VERB, &refusal, &nothing_moved)), index_at_tip)
        }
    })
}
