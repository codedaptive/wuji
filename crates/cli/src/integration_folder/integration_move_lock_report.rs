//! The report of an integration folder move whose lock, the folder's own or the op log's, was not taken.

use folders::FolderError;
use oplog::OplogError;

use crate::lock::{scoped_lock_report, unrecorded_move_lock_report};
use crate::report::Report;

/// `done`, the caller's line saying what already happened, is the first line of each report; a held lock is busy
/// (exit 4) naming its holder. Oplog's Lock, met when folders::move_folder applies its folder-move op after moving
/// the files and index: unrecorded_move_lock_report(verb, lock). Lock: scoped_lock_report(verb, lock, "the
/// integration folder move did not run"); folders::move_folder takes no folder lock itself, so its own errors never
/// carry one. Every other error: None.
pub fn integration_move_lock_report(verb: &str, done: &str, error: &FolderError) -> Option<Report> {
    let mut report = match error {
        FolderError::Oplog(OplogError::Lock(lock)) => unrecorded_move_lock_report(verb, lock),
        FolderError::Lock(lock) => scoped_lock_report(verb, lock, "the integration folder move did not run"),
        _ => return None,
    };
    report.lines.insert(0, done.to_string());
    Some(report)
}
