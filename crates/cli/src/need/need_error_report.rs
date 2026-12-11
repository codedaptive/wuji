//! need_error_report: the report of a `ccwuji need` that folders refused or that failed.
//! need_error_report_tests covers the Plan and NotAFolder arms and a held op log lock. The Lock and fallback arms
//! are pure too: lock_report, failure_report and FolderError's Display map a FolderError value (plain data a test can
//! build) to a Report with no I/O, so a unit test can cover them as well.

use folders::FolderError;
use oplog::OplogError;

use crate::folder::OWN_NOT_A_FOLDER_NEXT;
use crate::lock::lock_report;
use crate::report::{failure_report, ExitCode, Report};

/// Plan (a path the plan refuses: `.` itself, the whole tree; empty, absolute, holding NUL or a line break, or with
/// a ".", ".." or empty component) is exit 3 with the plan's reason, next a path inside the repository. NotAFolder
/// (the folder need runs in, its own, is not a Wuji folder) is exit 3 naming the folder and why, owned by this
/// request, next OWN_NOT_A_FOLDER_NEXT (SPEC-cli 01, "A folder that is not a Wuji folder"). Lock (the folders lock
/// folders::need_waiting takes is held past its bound or cannot be taken) and Oplog with a Lock (the op log's own
/// lock) are lock_report. Every other error is failure_report.
pub fn need_error_report(error: &FolderError) -> Report {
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
