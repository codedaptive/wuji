//! The report of a `ccwuji folder` sub-verb that folders refused or failed. folders' own Display text is never printed
//! for a folders variant: it names steps that are not cli commands; the why is folder_error_why's facts and the
//! exit and next are folder_refusal's, the owner folder_error_owner's.
//! folder_error_report_tests covers a refusal's owner reaching the report and a failure that keeps folder_refusal's
//! next (StepRefused); folder_refusal_tests, folder_error_why_tests and folder_error_owner_tests cover the decisions
//! it joins, and the integration tests crates/cli/tests/folder_runs/run_folder_{zone,request,remove,keep,drop}_tests.rs
//! its refusals (ZoneBranchMissing, NotRemovedUnsaved, AttemptsRemain, ZoneFolder, AttemptsUnsaved,
//! FolderUnreachable) through the binary.

use folders::FolderError;
use oplog::OplogError;

use super::{folder_error_owner, folder_error_why, folder_refusal};
use crate::lock::lock_report;
use crate::report::{failure_report, ExitCode, Report};

const VERB: &str = "folder";

/// Lock, and Oplog with a Lock (the op log's own lock), are lock_report("folder"). Git and every other Oplog are
/// failure_report with the inner error's own text (gitio's and oplog's, not folders'), DiskProbe with its path and
/// reason, Io and StepRefused with folder_error_why's line and folder_refusal's next, each led by "ccwuji folder
/// <sub>". Every other variant is exit 3, outcome "refused", folder_error_why's lines, folder_refusal's next and
/// folder_error_owner's owner (None for most), NotAFolder's as the own folder's when `sub` is remove, keep, drop or
/// release (remove on the path it is given, keep and drop on the request's attempt folders, release on the request
/// folder; widen, narrow and refresh are not, as their folder can be a zone folder).
pub fn folder_error_report(sub: &str, error: &FolderError) -> Report {
    let failed = |what: String| failure_report(VERB, &format!("ccwuji folder {sub}: {what}"));
    match error {
        FolderError::Lock(lock) | FolderError::Oplog(OplogError::Lock(lock)) => lock_report(VERB, lock),
        FolderError::Git(git) => failed(git.to_string()),
        FolderError::Oplog(oplog) => failed(oplog.to_string()),
        FolderError::DiskProbe { path, reason } => {
            failed(format!("the free disk at {} could not be read: {reason}", path.display()))
        }
        other => match folder_refusal(other) {
            Some((ExitCode::Refused, next)) => Report {
                verb: VERB.to_string(),
                exit: ExitCode::Refused,
                outcome: "refused".to_string(),
                lines: folder_error_why(other),
                owner: folder_error_owner(other, matches!(sub, "remove" | "keep" | "drop" | "release")),
                next,
                fields: Vec::new(),
            },
            // Io and StepRefused, which folder_refusal answers with Failure: its next, not failure_report's.
            Some((_, next)) => Report { next, ..failed(folder_error_why(other).join("; ")) },
            None => failed(folder_error_why(other).join("; ")),
        },
    }
}
