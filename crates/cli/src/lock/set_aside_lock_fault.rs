use folders::FolderError;
use wuji_types::{LockError, OplogError};

use super::{busy_lock_report, folder_lock_fault_after, NOTHING_SET_ASIDE};
use crate::report::{rescoped_lines, Report};

pub(crate) fn set_aside_lock_fault(error: &FolderError) -> Option<Report> {
    match error {
        FolderError::Lock(lock) | FolderError::Oplog(OplogError::Lock(lock))
            if matches!(lock, LockError::Held { .. } | LockError::TakeoverInProgress { .. } | LockError::Contended { .. }) =>
        {
            Some(busy_lock_report("folder", lock, NOTHING_SET_ASIDE))
        }
        _ => {
            let mut report = folder_lock_fault_after("folder", error)?;
            report.lines = rescoped_lines(report.lines, Some(NOTHING_SET_ASIDE));
            Some(report)
        }
    }
}
