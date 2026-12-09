//! saved_state_failure: the report of a folder_saved_state error in `ccwuji folder remove`, plain or --drop.
//! No sibling test: it joins attempt_branch, attempt_head_next and snapshot_failure, each tested where it lives; the
//! integration test crates/cli/tests/folder_runs/run_folder_remove_tests.rs covers it through the binary (an attempt
//! folder with an unborn HEAD, next checking out the try branch).

use folders::plan::attempt_branch;
use snapshot::{SnapshotError, SnapshotTarget};

use crate::join::snapshot_failure;
use crate::report::{attempt_head_next, Report};

const VERB: &str = "folder";

/// snapshot_failure for `error`, its next attempt_head_next's when that gives one, with `target`'s try branch when it
/// is an attempt's and attempt_branch can name it. The next is read first: snapshot_failure takes the error.
pub fn saved_state_failure(target: &SnapshotTarget, error: SnapshotError) -> Report {
    let branch = target.attempt.and_then(|k| attempt_branch(&target.zone, &target.request, k).ok());
    let next = attempt_head_next(&error, branch.as_deref());
    let report = snapshot_failure(VERB, error);
    match next {
        Some(next) => Report { next, ..report },
        None => report,
    }
}
