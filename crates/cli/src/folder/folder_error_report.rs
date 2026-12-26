use wuji_types::{FolderError, OplogError};

use super::{folder_error_fields, folder_error_owner, folder_refusal, folder_refusal_outcome};
use verbs::folder::{folder_error_why_for, partly_removed_report};
use verbs::lock::{folder_lock_fault, lock_report};
use verbs::report::{commit_signing_report, failure_report, ExitCode, Holder, Report};

const VERB: &str = "folder";

pub fn folder_error_report(sub: &str, error: &FolderError) -> Report {
    if let Some(report) = folder_lock_fault(VERB, error) {
        return report;
    }
    let failed = |what: String| failure_report(VERB, &format!("ccwuji folder {sub}: {what}"));
    let own = matches!(sub, "remove" | "keep" | "drop" | "release");
    match error {
        FolderError::Lock(lock) | FolderError::Oplog(OplogError::Lock(lock)) => lock_report(VERB, lock),
        FolderError::Git(git) => commit_signing_report(VERB, git, None).unwrap_or_else(|| failed(git.to_string())),
        FolderError::Oplog(oplog) => failed(oplog.to_string()),
        FolderError::DiskProbe { path, reason } => {
            failed(format!("the free disk at {} could not be read: {reason}", path.display()))
        }
        FolderError::PartlyRemoved { path, .. } => partly_removed_report(VERB, error, path),
        other => match folder_refusal(other, own) {
            Some((ExitCode::Refused, next)) => Report {
                verb: VERB.to_string(),
                exit: ExitCode::Refused,
                outcome: folder_refusal_outcome(other).to_string(),
                lines: folder_error_why_for(other, own),
                owner: folder_error_owner(other, own, Holder::Request),
                next,
                fields: folder_error_fields(other),
            },
            Some((_, next)) => Report { next, ..failed(folder_error_why_for(other, own).join("; ")) },
            None => failed(folder_error_why_for(other, own).join("; ")),
        },
    }
}
