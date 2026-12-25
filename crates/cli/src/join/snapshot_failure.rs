//! The report of a snapshot or a save that failed or was refused inside a request verb.
//! snapshot_failure_tests covers it with snapshot::SnapshotError's Display, exported and pure
//! (so a unit test may use it).

use snapshot::SnapshotError;
use wuji_types::OplogError;

use crate::lock::scoped_lock_report;
use crate::report::{commit_signing_report, failure_report, repeat_head_refusal, Report};

/// An unborn or detached HEAD is repeat_head_refusal's refusal for `verb`, its one line the error's Display. The op
/// log's own lock (Oplog with a Lock) is scoped_lock_report's report for `verb`, its "; nothing ran" made "; the
/// snapshot did not run": a caller may have written before the snapshot (finish_pending_move writes the folder
/// record first), so "nothing ran" would be false. A Git error that is a signing failure is commit_signing_report's
/// for `verb`, with no moved line. Every other error is failure_report for `verb` with the error's Display text.
pub fn snapshot_failure(verb: &str, error: SnapshotError) -> Report {
    match error {
        SnapshotError::UnbornHead { .. } | SnapshotError::DetachedHead { .. } => {
            repeat_head_refusal(verb, vec![error.to_string()])
        }
        SnapshotError::Oplog(OplogError::Lock(lock)) => scoped_lock_report(verb, &lock, "the snapshot did not run"),
        SnapshotError::Git(ref git) => {
            commit_signing_report(verb, git, None).unwrap_or_else(|| failure_report(verb, &error.to_string()))
        }
        _ => failure_report(verb, &error.to_string()),
    }
}
