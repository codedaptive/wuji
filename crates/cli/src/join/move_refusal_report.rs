//! The report of a folder move that folders::move_folder_with_receipts refused during `ccwuji join`. folders' own
//! Display text is never printed: it carries next steps that are not cli commands; the facts are
//! folder_error_why_for's.

use folders::FolderError;
use oplog::OplogError;

use crate::folder::{folder_error_owner, folder_error_why, folder_error_why_for, folder_refusal, OWN_FOLDER_OWNER};
use crate::lock::scoped_lock_report;
use crate::report::{failure_report, with_moved_first, ExitCode, Report};

const VERB: &str = "join";

/// `moved` (moved_before's line for the refs the save and the snapshots before the move moved: run_join passes the
/// save's branch movement with them, finish_pending_move the snapshot's alone) is the first line of each report, then
/// `before` (what the join already did). Files in the way (MoveRefused) are exit 3 "refused": they
/// are listed, and once they are out of the way the next join, resolve, save or undo finishes the move first, since
/// the request branch already stands at the new tip. A branch at neither tip (BranchElsewhere) is exit 3
/// "refused" with folder_error_why's line. Any other variant folder_refusal refuses is exit 3 "refused" with
/// folder_error_why_for's lines and folder_refusal's next, both for the own folder (the folder moved is always
/// this request's, so a NotAFolder asks for a new request folder). The rest (Lock, Git, Oplog, DiskProbe, and Io
/// and StepRefused, which folder_refusal makes failures) are fallback_report's report with `moved` and `before`
/// ahead of its lines.
/// A refusal's owner is folder_error_owner's (own folder: the folder moved is always this request's), else this
/// request's folder, as for MoveRefused and BranchElsewhere.
pub fn move_refusal_report(error: &FolderError, before: Vec<String>, moved: Option<&str>) -> Report {
    let mut lines = with_moved_first(moved, before);
    let next = match error {
        FolderError::MoveRefused { paths, .. } => {
            lines.push("the folder could not move; these files stand in the way:".to_string());
            lines.extend(paths.iter().map(|path| format!("  {}", path.display())));
            lines.push(
                "the request branch already stands at the new tip; the next ccwuji join, ccwuji resolve, ccwuji save or ccwuji undo \
                 finishes the move first"
                    .to_string(),
            );
            "move those files out of the way, then ccwuji join".to_string()
        }
        FolderError::BranchElsewhere { .. } => {
            lines.extend(folder_error_why(error));
            "put the request branch back where Wuji left it, then ccwuji join".to_string()
        }
        other => match folder_refusal(other, true) {
            Some((ExitCode::Refused, next)) => {
                lines.extend(folder_error_why_for(other, true));
                next
            }
            _ => {
                let mut report = fallback_report(other);
                lines.append(&mut report.lines);
                report.lines = lines;
                return report;
            }
        },
    };
    Report {
        verb: VERB.to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines,
        owner: Some(folder_error_owner(error, true).unwrap_or_else(|| OWN_FOLDER_OWNER.to_string())),
        next,
        fields: Vec::new(),
    }
}

/// Lock (folders' own lock, `folders`) and Oplog with a Lock (the op log's own lock, `oplog`) are scoped_lock_report's
/// report: a held, taken-over or contended lock is busy (exit 4) naming the holder, its line ending "; the folder move
/// did not run" (a lock is refused before the step it guards, so nothing of the folder moved); any other lock error
/// is a failure with lock_report's text. Git and every other Oplog are failure_report with
/// the inner error's own text (gitio's and oplog's), DiskProbe with its path and reason. Every other variant (Io and
/// StepRefused, which folder_refusal makes failures) is failure_report with folder_error_why's lines joined by "; ".
fn fallback_report(error: &FolderError) -> Report {
    match error {
        FolderError::Lock(lock) | FolderError::Oplog(OplogError::Lock(lock)) => {
            scoped_lock_report(VERB, lock, "the folder move did not run")
        }
        FolderError::Git(git) => failure_report(VERB, &git.to_string()),
        FolderError::Oplog(oplog) => failure_report(VERB, &oplog.to_string()),
        FolderError::DiskProbe { path, reason } => {
            failure_report(VERB, &format!("the free disk at {} could not be read: {reason}", path.display()))
        }
        other => failure_report(VERB, &folder_error_why(other).join("; ")),
    }
}
