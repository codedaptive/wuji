use std::path::Path;

use wuji_types::{attempt_branch, SnapshotError, SnapshotTarget};

use verbs::join::snapshot_failure;
use verbs::report::{attempt_head_next, Holder, Report};

const VERB: &str = "folder";

pub fn saved_state_failure(target: &SnapshotTarget, error: SnapshotError, own: Option<&Path>) -> Report {
    let branch = match target {
        SnapshotTarget::Request { zone, request, attempt: Some(k), .. } => attempt_branch(zone, request, *k).ok(),
        SnapshotTarget::Request { attempt: None, .. } | SnapshotTarget::Checkout { .. } => None,
    };
    let next = attempt_head_next(&error, branch.as_deref());
    let report = snapshot_failure(VERB, error, Holder::of(target), own);
    match next {
        Some(next) => Report { next, ..report },
        None => report,
    }
}
