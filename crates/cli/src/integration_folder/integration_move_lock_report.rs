//! The report of an integration folder move that a lock refused: folders' own lock or the op log's.

use folders::FolderError;
use oplog::OplogError;

use crate::lock::scoped_lock_report;
use crate::report::Report;

/// Lock (folders' own lock, `folders`) and Oplog with a Lock (the op log's own lock, `oplog`) are Some:
/// scoped_lock_report(verb, lock) with `done` (the caller's line saying what already happened) as its first line. A
/// held, taken-over or contended lock is busy (exit 4) naming the holder, its line ending "; the integration folder
/// move did not run" (a lock is refused before the step it guards, so nothing of the folder moved); any other lock
/// error is a failure with lock_report's text. Every other error is None.
pub(crate) fn integration_move_lock_report(verb: &str, done: &str, error: &FolderError) -> Option<Report> {
    let (FolderError::Lock(lock) | FolderError::Oplog(OplogError::Lock(lock))) = error else {
        return None;
    };
    let mut report = scoped_lock_report(verb, lock, "the integration folder move did not run");
    report.lines.insert(0, done.to_string());
    Some(report)
}
