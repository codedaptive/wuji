//! need_error_report: the report of a `ccwuji need` that folders refused or that failed.
//! need_error_report_tests covers the Plan and NotAFolder arms and a held op log lock. The Lock and fallback arms
//! are pure too: lock_report, failure_report and FolderError's Display map a FolderError value (plain data a test can
//! build) to a Report with no I/O, so a unit test can cover them as well.

use folders::FolderError;
use oplog::OplogError;

use crate::lock::{folder_lock_fault, lock_report};
use crate::report::{failure_report, ExitCode, Report, OWN_NOT_A_FOLDER_NEXT};

pub fn need_error_report(error: &FolderError) -> Report {
    if let Some(report) = folder_lock_fault("need", error) {
        return report;
    }
    match error {
        FolderError::Plan(plan) => refused(plan.reason.clone(), "ccwuji need <a path inside the repository>"),
        FolderError::NotAFolder { path, reason } => refused(
            format!("{} is not a Wuji folder: {reason}", path.display()),
            OWN_NOT_A_FOLDER_NEXT,
        ),
        FolderError::Lock(lock) | FolderError::Oplog(OplogError::Lock(lock)) => lock_report("need", lock),
        other => failure_report("need", &other.to_string()),
    }
}

fn refused(line: String, next: &str) -> Report {
    Report {
        verb: "need".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![line],
        owner: Some("this request".to_string()),
        next: next.to_string(),
        fields: Vec::new(),
    }
}
