use wuji_types::SnapshotError;
use wuji_types::OplogError;

use crate::lock::scoped_lock_report;
use crate::report::{commit_signing_report, failure_report, repeat_head_refusal, Holder, Report};

pub fn snapshot_failure(verb: &str, error: SnapshotError, holder: Holder) -> Report {
    match error {
        SnapshotError::UnbornHead { .. } | SnapshotError::DetachedHead { .. } => {
            repeat_head_refusal(verb, vec![error.to_string()], holder)
        }
        SnapshotError::Oplog(OplogError::Lock(lock)) => scoped_lock_report(verb, &lock, "the snapshot did not run"),
        SnapshotError::Git(ref git) => {
            commit_signing_report(verb, git, None).unwrap_or_else(|| failure_report(verb, &error.to_string()))
        }
        _ => failure_report(verb, &error.to_string()),
    }
}
