//! The report of an integration folder move whose op log lock was not taken.

use folders::FolderError;
use oplog::OplogError;

use crate::lock::unrecorded_move_lock_report;
use crate::report::Report;

/// Oplog's Lock, met when folders::move_folder applies its folder-move op after moving the files and index:
/// unrecorded_move_lock_report(verb, lock) with `done`, the caller's line saying what already happened, as its
/// first line; a held lock is busy (exit 4) naming its holder. Every other error: None.
pub fn integration_move_lock_report(verb: &str, done: &str, error: &FolderError) -> Option<Report> {
    let mut report = match error {
        FolderError::Oplog(OplogError::Lock(lock)) => unrecorded_move_lock_report(verb, lock),
        _ => return None,
    };
    report.lines.insert(0, done.to_string());
    Some(report)
}
