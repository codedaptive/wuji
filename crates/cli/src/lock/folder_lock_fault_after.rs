use folders::FolderError;

use super::folder_lock_fault;
use crate::report::Report;

pub(crate) fn folder_lock_fault_after(verb: &str, error: &FolderError) -> Option<Report> {
    Some(Report {
        next: "report this line".into(),
        ..folder_lock_fault(verb, error)?
    })
}
