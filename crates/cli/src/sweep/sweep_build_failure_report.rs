use wuji_types::{FolderError, OplogError};

use verbs::folder::{folder_error_owner, folder_error_why, partly_removed_report};
use verbs::lock::{folder_lock_fault, folder_lock_fault_after, scoped_lock_report};
use verbs::report::{ExitCode, Holder, OutValue, Report};
use crate::upkeep::folders_error_report;

pub fn sweep_build_failure_report(deleted: &[String], error: &FolderError) -> Report {
    let mut lines = vec!["the refs listed were deleted; clearing the idle build dirs failed".to_string()];
    lines.extend(deleted.iter().map(|refname| format!("deleted {refname}")));
    let fault = if deleted.is_empty() { folder_lock_fault("sweep", error) } else { folder_lock_fault_after("sweep", error) };
    if let Some(fault) = fault {
        return with_deleted(lines, deleted, fault);
    }
    match error {
        FolderError::Lock(lock) | FolderError::Oplog(OplogError::Lock(lock)) => {
            return with_deleted(lines, deleted, scoped_lock_report("sweep", lock, "the build dirs were not cleared"));
        }
        FolderError::RemovedMeanwhile { .. } => {
            return with_deleted(lines, deleted, folders_error_report("sweep", error));
        }
        FolderError::PartlyRemoved { path, .. } => {
            return with_deleted(lines, deleted, partly_removed_report("sweep", error, path));
        }
        FolderError::Git(_) => lines.push("a git run failed".to_string()),
        FolderError::Oplog(OplogError::Git(git)) => lines.push(format!("git failed inside the op log: {git}")),
        FolderError::Oplog(_) => lines.push("the op log could not be read or written".to_string()),
        FolderError::DiskProbe { path, reason } => {
            lines.push(format!("the free disk at {} could not be read: {reason}", path.display()))
        }
        FolderError::Plan(_)
        | FolderError::Record { .. }
        | FolderError::Io { .. }
        | FolderError::BelowFloor(_)
        | FolderError::DifferentFolder { .. }
        | FolderError::NotAFolder { .. }
        | FolderError::BranchCheckedOut { .. }
        | FolderError::BranchExists { .. }
        | FolderError::ZoneBranchMissing { .. }
        | FolderError::ParentMissing { .. }
        | FolderError::CheckoutFolder { .. }
        | FolderError::RequestBranchMissing { .. }
        | FolderError::AttemptMissing { .. }
        | FolderError::AttemptsUnsaved { .. }
        | FolderError::AttemptsRemain { .. }
        | FolderError::OrphanAttempt { .. }
        | FolderError::OrphanWithoutSnapshot { .. }
        | FolderError::RequestMovedOn { .. }
        | FolderError::AttemptFolder { .. }
        | FolderError::NotSaved { .. }
        | FolderError::MoveRefused { .. }
        | FolderError::BranchElsewhere { .. }
        | FolderError::NotRemovedUnsaved { .. }
        | FolderError::NotJoined { .. }
        | FolderError::NotOnParent { .. }
        | FolderError::ZoneFolder { .. }
        | FolderError::RefMoved { .. }
        | FolderError::AttemptRefsLeft { .. }
        | FolderError::RemovedRefsLeft { .. }
        | FolderError::ExtraRefRefused { .. }
        | FolderError::FolderUnreachable { .. }
        | FolderError::StepRefused { .. } => lines.extend(folder_error_why(error)),
    }
    Report {
        verb: "sweep".to_string(),
        exit: ExitCode::Failure,
        outcome: "failed".to_string(),
        lines,
        owner: folder_error_owner(error, false, Holder::Request),
        next: "repeat the same command".to_string(),
        fields: vec![("deleted".to_string(), OutValue::Texts(deleted.to_vec()))],
    }
}

fn with_deleted(mut lines: Vec<String>, deleted: &[String], report: Report) -> Report {
    lines.extend(report.lines);
    let mut fields = report.fields;
    fields.push(("deleted".to_string(), OutValue::Texts(deleted.to_vec())));
    Report { lines, fields, ..report }
}
