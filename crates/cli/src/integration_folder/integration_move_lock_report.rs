use folders::FolderError;
use wuji_types::OplogError;

use crate::lock::{folder_lock_fault_after, scoped_lock_report};
use crate::report::Report;

pub(crate) fn integration_move_lock_report(verb: &str, done: &str, error: &FolderError) -> Option<Report> {
    let (FolderError::Lock(lock) | FolderError::Oplog(OplogError::Lock(lock))) = error else {
        return None;
    };
    let mut report = folder_lock_fault_after(verb, error)
        .unwrap_or_else(|| scoped_lock_report(verb, lock, "the integration folder move did not run"));
    report.lines.insert(0, done.to_string());
    Some(report)
}
