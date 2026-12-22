//! The report of a `ccwuji disk` or `ccwuji sweep` that folders refused or failed. folders' own Display text, and
//! gitio's and oplog's inside it, is never printed: the why is the cli's words or folder_error_why's facts, except
//! that lock_report prints a lock error it has no words for (any other lock error) through its own.

use folders::FolderError;
use oplog::OplogError;

use crate::folder::{folder_error_owner, folder_error_why, folder_refusal};
use crate::lock::{folder_lock_fault, lock_report};
use crate::report::{failure_report, next_word, ExitCode, Report};

pub fn folders_error_report(verb: &str, error: &FolderError) -> Report {
    if let Some(report) = folder_lock_fault(verb, error) {
        return report;
    }
    let failed = |what: String| failure_report(verb, &format!("ccwuji {verb}: {what}"));
    match error {
        FolderError::Lock(lock) | FolderError::Oplog(OplogError::Lock(lock)) => lock_report(verb, lock),
        FolderError::Git(_) => failed("a git run failed".to_string()),
        FolderError::Oplog(_) => failed("the op log could not be read or written".to_string()),
        FolderError::DiskProbe { path, reason } => {
            failed(format!("the free disk at {} could not be read: {reason}", path.display()))
        }
        FolderError::ExtraRefRefused { refname, .. } => why_report(
            verb,
            error,
            ExitCode::Refused,
            format!("ccwuji {verb} with the same words without --ref {}, with --actor <name>", next_word(refname)),
        ),
        FolderError::Plan(_)
        | FolderError::Record { .. }
        | FolderError::Io { .. }
        | FolderError::BelowFloor(_)
        | FolderError::DifferentFolder { .. }
        | FolderError::NotAFolder { .. }
        | FolderError::BranchCheckedOut { .. }
        | FolderError::BranchExists { .. }
        | FolderError::ZoneBranchMissing { .. }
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
        | FolderError::ZoneFolder { .. }
        | FolderError::RefMoved { .. }
        | FolderError::AttemptRefsLeft { .. }
        | FolderError::RemovedMeanwhile { .. }
        | FolderError::RemovedRefsLeft { .. }
        | FolderError::FolderUnreachable { .. }
        | FolderError::StepRefused { .. } => match folder_refusal(error, false) {
            Some((exit, next)) => why_report(verb, error, exit, next),
            None => failed("folders refused it for a reason the cli has no words for".to_string()),
        },
    }
}

/// folder_error_why's lines under `verb` with `exit`, `next` and folder_error_owner's owner; outcome "refused" for
/// exit 3, else "failed".
fn why_report(verb: &str, error: &FolderError, exit: ExitCode, next: String) -> Report {
    let outcome = if exit == ExitCode::Refused { "refused" } else { "failed" };
    Report {
        verb: verb.to_string(),
        exit,
        outcome: outcome.to_string(),
        lines: folder_error_why(error),
        owner: folder_error_owner(error, false),
        next,
        fields: Vec::new(),
    }
}
