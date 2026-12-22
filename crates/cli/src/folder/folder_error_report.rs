//! The report of a `ccwuji folder` sub-verb that folders refused or failed. folders' own Display text is never printed
//! for a folders variant: it names steps that are not cli commands; the why is folder_error_why_for's facts and the
//! exit and next are folder_refusal's, the owner folder_error_owner's.
//! folder_error_report_tests covers a refusal's owner reaching the report, NotAFolder's whole report on the verb's own
//! folder and on a path in the way, and a failure that keeps folder_refusal's next (StepRefused); folder_refusal_tests,
//! folder_error_why_for_tests, folder_error_why_tests and folder_error_owner_tests cover the decisions
//! it joins, and the integration tests crates/cli/tests/folder_runs/run_folder_{zone,request,remove,keep,drop}_tests.rs
//! its refusals (ZoneBranchMissing, NotRemovedUnsaved, AttemptsRemain, ZoneFolder, AttemptsUnsaved,
//! FolderUnreachable) through the binary.

use folders::FolderError;
use oplog::OplogError;

use super::{folder_error_owner, folder_error_why_for, folder_refusal};
use crate::lock::{folder_lock_fault, lock_report};
use crate::report::{commit_signing_report, failure_report, ExitCode, Report};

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
        other => match folder_refusal(other, own) {
            Some((ExitCode::Refused, next)) => Report {
                verb: VERB.to_string(),
                exit: ExitCode::Refused,
                outcome: "refused".to_string(),
                lines: folder_error_why_for(other, own),
                owner: folder_error_owner(other, own),
                next,
                fields: Vec::new(),
            },
            // Io and StepRefused, which folder_refusal answers with Failure: its next, not failure_report's.
            Some((_, next)) => Report { next, ..failed(folder_error_why_for(other, own).join("; ")) },
            None => failed(folder_error_why_for(other, own).join("; ")),
        },
    }
}
