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
    match written {
        Ok(CommitPathsOutcome::Committed { commit, .. }) => Ok(commit),
        Ok(CommitPathsOutcome::Same) if index_at_tip => {
            Err((Ok(commit_files_report(&zone_ref, tip, None, paths, squash_zone_next(zone))), true))
        }
        Ok(CommitPathsOutcome::Same) => Err((Ok(same_staged_report(&zone_ref, tip, paths)), false)),
        Err(CommitPathsFailure::Paths(error)) => {
            Err((Err(commit_paths_error_report(VERB, &error)), !matches!(error, CommitPathsError::IndexNotSet { .. })))
        }
        Err(CommitPathsFailure::HookRefused(refusal)) => Err((
            Err(hooked_commit_refusal_report(
                VERB,
                &refusal,
                &format!("no commit was written; {zone_ref} did not move and the folder's index is as it was"),
            )),
            index_at_tip,
        )),
    }
}
