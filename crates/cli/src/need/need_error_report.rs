use wuji_types::{FolderError, OplogError};

use verbs::lock::{folder_lock_fault, lock_report};
use verbs::report::{failure_report, ExitCode, Holder, Report, OWN_NOT_A_FOLDER_NEXT};

pub fn need_error_report(error: &FolderError, holder: Holder) -> Report {
    if let Some(report) = folder_lock_fault("need", error) {
        return report;
    }
    match error {
        FolderError::RemovedMeanwhile { .. } => crate::upkeep::folders_error_report("need", error),
        FolderError::Plan(plan) => refused(plan.reason.clone(), "ccwuji need <a path inside the repository>", holder),
        FolderError::NotAFolder { path, reason } => refused(
            format!("{} is not a Wuji folder: {reason}", path.display()),
            OWN_NOT_A_FOLDER_NEXT,
            holder,
        ),
        FolderError::Lock(lock) | FolderError::Oplog(OplogError::Lock(lock)) => lock_report("need", lock),
        other => failure_report("need", &other.to_string()),
    }
}

fn refused(line: String, next: &str, holder: Holder) -> Report {
    Report {
        verb: "need".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![line],
        owner: Some(holder.owner().to_string()),
        next: next.to_string(),
        fields: Vec::new(),
    }
}
