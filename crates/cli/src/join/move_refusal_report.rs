use wuji_types::{FolderError, OplogError};

use crate::folder::{folder_error_fields, folder_error_owner, folder_refusal};
use verbs::folder::{folder_error_why, folder_error_why_for};
use verbs::lock::scoped_lock_report;
use verbs::report::{failure_report, with_moved_first, ExitCode, Holder, Report};

const VERB: &str = "join";

pub fn move_refusal_report(
    error: &FolderError,
    before: Vec<String>,
    moved: Option<&str>,
    holder: Holder,
) -> Report {
    let mut lines = with_moved_first(moved, before);
    let next = match error {
        FolderError::MoveRefused { paths, .. } => {
            lines.push("the folder could not move; these files stand in the way:".to_string());
            lines.extend(paths.iter().map(|path| format!("  {}", path.display())));
            lines.push(format!(
                "{} already stands at the new tip; the next ccwuji join, ccwuji resolve, ccwuji save or ccwuji undo \
                 finishes the move first",
                holder.moved_branch()
            ));
            "move those files out of the way, then ccwuji join".to_string()
        }
        FolderError::BranchElsewhere { .. } => {
            lines.extend(folder_error_why(error));
            format!("put {} back where Wuji left it, then ccwuji join", holder.moved_branch())
        }
        FolderError::NotAFolder { .. } => {
            lines.extend(folder_error_why_for(error, true));
            holder.not_a_folder_next().to_string()
        }
        other => match folder_refusal(other, true) {
            Some((ExitCode::Refused, next)) => {
                lines.extend(folder_error_why_for(other, true));
                next
            }
            _ => {
                if lines.is_empty() {
                    return fallback_report(other);
                }
                let mut report = verbs::lock::folder_lock_fault_after(VERB, other)
                    .unwrap_or_else(|| fallback_report(other));
                lines.append(&mut report.lines);
                report.lines = lines;
                return report;
            }
        },
    };
    Report {
        verb: VERB.to_string(),
        exit: ExitCode::Refused,
        outcome: crate::folder::folder_refusal_outcome(error).to_string(),
        lines,
        owner: Some(folder_error_owner(error, true, holder).unwrap_or_else(|| holder.folder_owner().to_string())),
        next,
        fields: folder_error_fields(error),
    }
}

fn fallback_report(error: &FolderError) -> Report {
    if let Some(report) = verbs::lock::folder_lock_fault(VERB, error) {
        return report;
    }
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
