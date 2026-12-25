//! evidence_error_report: the answer of `ccwuji evidence add` when land's record_evidence refused or failed.

use land::EvidenceError;
use wuji_types::OplogError;

use crate::lock::lock_report;
use crate::report::{commit_signing_report, failure_report, ExitCode, Report};

const VERB: &str = "evidence";

/// BadName and BadDetail: exit 3, outcome "refused", land's own text (nothing was recorded), no owner, and the next
/// step that fixes the word. Oplog with a Lock: lock_report, so a held op log lock is busy (exit 4) naming its
/// holder. Git: commit_signing_report for an evidence record commit git could not sign. Every other Git and every
/// other Oplog: failure_report (exit 5) with land's text.
pub fn evidence_error_report(error: &EvidenceError) -> Report {
    let next = match error {
        EvidenceError::BadName { .. } => "name the evidence with lowercase letters, digits and -, 1 to 40 characters, \
                                          then repeat",
        EvidenceError::BadDetail { .. } => "give the detail as one line, then repeat",
        EvidenceError::Oplog(OplogError::Lock(lock)) => return lock_report(VERB, lock),
        EvidenceError::Git(git_error) => {
            return commit_signing_report(VERB, git_error, None)
                .unwrap_or_else(|| failure_report(VERB, &error.to_string()))
        }
        EvidenceError::Oplog(_) => return failure_report(VERB, &error.to_string()),
    };
    Report {
        verb: VERB.to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![error.to_string()],
        owner: None,
        next: next.to_string(),
        fields: Vec::new(),
    }
}
