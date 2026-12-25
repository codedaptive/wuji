use folders::FolderError;
use wuji_types::OplogError;

use crate::lock::{folder_lock_fault, lock_report};
use crate::report::{failure_report, ExitCode, Report, OWN_NOT_A_FOLDER_NEXT};

pub fn need_error_report(error: &FolderError) -> Report {
    if let Some(report) = folder_lock_fault("need", error) {
        return report;
    }
    match error {
        FolderError::RemovedMeanwhile { .. } => crate::upkeep::folders_error_report("need", error),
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
