use folders::FolderError;
use oplog::LockError;

use super::{busy_lock_report, folder_lock_fault, scoped_lines, NOTHING_SET_ASIDE};
use crate::report::Report;

pub(crate) fn set_aside_lock_fault(error: &FolderError) -> Option<Report> {
    if let FolderError::Lock(
        lock @ (LockError::Held { .. } | LockError::TakeoverInProgress { .. } | LockError::Contended { .. }),
    ) = error
    {
        return Some(busy_lock_report("folder", lock, NOTHING_SET_ASIDE));
    }
    let mut report = folder_lock_fault("folder", error)?;
    report.lines = scoped_lines(report.lines, NOTHING_SET_ASIDE);
    report.next = "report this line".to_string();
    Some(report)
}
