//! The report of a `ccwuji sweep` whose refs were deleted and whose build dir sweep then failed. Its lines name
//! the refs deleted: they are gone, so a repeat sweeps only the build dirs.

use folders::FolderError;
use oplog::{LockError, OplogError};

use crate::folder::{folder_error_owner, folder_error_why};
use crate::lock::scoped_lock_report;
use crate::report::{ExitCode, OutValue, Report};

/// A first line that the refs were deleted and clearing the idle build dirs failed, then one line per deleted ref.
/// Lock, and Oplog's Lock: then scoped_lock_report's lines, its "; nothing ran" made "; the build dirs were not
/// cleared", with its exit, outcome, owner and next (a held lock is busy, exit 4, naming its holder; a lock error
/// it has no words for stays exit 5) and its fields followed by deleted. Every other error: exit 5, outcome
/// "failed", then why: folder_error_why's lines, or for Git, Oplog and DiskProbe (which it leaves empty) the cli's
/// own words, never another crate's Display; owner: folder_error_owner's (not own folder; None for most); next: repeat
/// the same command; field: deleted.
pub fn sweep_build_failure_report(deleted: &[String], error: &FolderError) -> Report {
    let mut lines = vec!["the refs listed were deleted; clearing the idle build dirs failed".to_string()];
    lines.extend(deleted.iter().map(|refname| format!("deleted {refname}")));
    match error {
        FolderError::Lock(lock) | FolderError::Oplog(OplogError::Lock(lock)) => {
            return lock_failure(lines, deleted, lock)
        }
        FolderError::Git(_) => lines.push("a git run failed".to_string()),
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
        owner: folder_error_owner(error, false),
        next: "repeat the same command".to_string(),
        fields: vec![("deleted".to_string(), OutValue::Texts(deleted.to_vec()))],
    }
}

/// `lines` then scoped_lock_report's lines; its fields then deleted; the rest is scoped_lock_report's.
fn lock_failure(mut lines: Vec<String>, deleted: &[String], lock: &LockError) -> Report {
    let report = scoped_lock_report("sweep", lock, "the build dirs were not cleared");
    lines.extend(report.lines);
    let mut fields = report.fields;
    fields.push(("deleted".to_string(), OutValue::Texts(deleted.to_vec())));
    Report { lines, fields, ..report }
}
