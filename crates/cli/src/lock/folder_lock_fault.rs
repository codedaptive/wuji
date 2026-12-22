use folders::FolderError;

use super::folder_lock_fault_line;
use crate::report::{failure_report, Report};

pub(crate) fn folder_lock_fault(verb: &str, error: &FolderError) -> Option<Report> {
    let mut report = failure_report(verb, &folder_lock_fault_line(error)?);
    report.next = "report this line; nothing changed".to_string();
    Some(report)
}
