//! The report of an integration folder move whose lock, the folder's own or the op log's, was not taken.

use folders::FolderError;
use oplog::OplogError;

use crate::lock::scoped_lock_report;
use crate::report::Report;

/// Lock and Oplog's Lock: scoped_lock_report(verb, lock, "the integration folder move did not run") with `done`,
/// the caller's line saying what already happened, as its first line; a held lock is busy (exit 4) naming its
/// holder. Every other error: None.
pub fn integration_move_lock_report(verb: &str, done: &str, error: &FolderError) -> Option<Report> {
    let (FolderError::Lock(lock) | FolderError::Oplog(OplogError::Lock(lock))) = error else {
        return None;
    };
    let mut report = scoped_lock_report(verb, lock, "the integration folder move did not run");
    report.lines.insert(0, done.to_string());
    Some(report)
}
