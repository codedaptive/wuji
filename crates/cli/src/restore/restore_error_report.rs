//! The report of an op log refusal during `ccwuji restore`.

use wuji_types::OplogError;

use verbs::lock::lock_report;
use verbs::report::{failure_report, next_word, ExitCode, Report};

/// `text` is `error` as the op log words it (its Display, passed in by the caller), which already says what to do.
/// UnknownOp, ValueUnknown, BadMove, Protected and EvidenceRecord are exit 3 "refused" with `text` as the one line
/// and a next step that runs now: UnknownOp "ccwuji log"; ValueUnknown "ccwuji log --ref <ref>", the ref a fill-in
/// word (report::next_word: one shell word in plain, raw in --json); BadMove, Protected and EvidenceRecord (a ref
/// under refs/wuji/evidence/, never moved) in words, Protected owned by its protector. Lock, the op log's own lock
/// not taken, is lock_report's (busy, exit 4, naming the holder), with no `text`. Anything else is the op log or git
/// failing: failure_report.
pub fn restore_error_report(error: &OplogError, text: &str) -> Report {
    let (next, owner) = match error {
        OplogError::UnknownOp { .. } => ("ccwuji log".to_string(), None),
        OplogError::ValueUnknown { refname, .. } => (format!("ccwuji log --ref {}", next_word(refname)), None),
        OplogError::BadMove { refname, .. } => {
            (format!("name {refname:?} by its full, valid ref name, then repeat"), None)
        }
        OplogError::Protected { refname, by, .. } => {
            (format!("restore without {refname}, or ask {by}, which protects it"), Some(by.clone()))
        }
        OplogError::EvidenceRecord { refname } => {
            (format!("restore without {refname}: an evidence record is never moved"), None)
        }
        OplogError::Lock(lock) => return lock_report("restore", lock),
        _ => return failure_report("restore", text),
    };
    Report {
        verb: "restore".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![text.to_string()],
        owner,
        next,
        fields: Vec::new(),
    }
}
