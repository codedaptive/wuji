//! The report of a landing or backup verb whose op log read or write failed, or refused to move a protected ref.
//! land_error_report, squash_error_report, withdraw_error_report and backup/backup_error_report call it for their
//! Oplog arm. A protected ref's refusal names the ref, its protector and the move refused, never oplog's Display text.
//!
//! It is the one exception to those reports' rule that gitio's and oplog's Display texts are never printed: for a
//! git failure in the op log it prints the GitError's args, exit code and first stderr line (its fields, not its
//! Display), since a git run that failed in the op log otherwise reads as an unreadable op log. A lock error of the
//! op log is lock_report's report, which prints oplog's own text only for a lock error it has no words for (any
//! other lock error).

use gitio::Oid;
use oplog::OplogError;

use super::landing_refusal;
use crate::lock::lock_report;
use crate::report::{failure_report, is_zero_oid, Report};

/// - Lock: the op log's own lock could not be taken or released; lock_report answers it, so a held lock is busy
///   (exit 4) naming its holder and since.
/// - Protected: refused (exit 3), owner "whoever publishes this repository", the line naming the ref, its protector
///   and the move it refused (a delete, or a move from the ref's oid, "nothing" when absent, to the new one); next
///   finds what moved the ref in the log, then repeats.
/// - Git: failure_report "git failed inside the op log", then the line `git <args> exited <code>:
///   <stderr's first line, trimmed>`, the code written "with no exit code" when git gave none.
/// - Every other variant: failure_report "the op log could not be read or written".
///
/// Git and every other variant: exit 5, outcome "failed", no owner, next "repeat the same command", no fields.
/// They say nothing about what moved or whether an op's intent was left open: that depends on which of the op
/// log's git runs failed, which the error does not say.
pub(crate) fn oplog_failure_report(verb: &str, error: &OplogError) -> Report {
    let git = match error {
        OplogError::Lock(lock) => return lock_report(verb, lock),
        OplogError::Protected { refname, current, new, by } => {
            return protected_refusal(verb, refname, current.as_ref(), new, by)
        }
        OplogError::Git(git) => git,
        _ => return failure_report(verb, "the op log could not be read or written"),
    };
    let code = git.code.map_or_else(|| "with no exit code".to_string(), |code| code.to_string());
    let stderr = git.stderr.lines().next().unwrap_or("").trim();
    let mut report = failure_report(verb, "git failed inside the op log");
    report.lines.push(format!("git {} exited {code}: {stderr}", git.args.join(" ")));
    report
}

/// A protected ref's move that is neither a fast-forward nor a creation: an all-zero `new` is a delete, a None
/// `current` an absent ref.
fn protected_refusal(verb: &str, refname: &str, current: Option<&Oid>, new: &Oid, by: &str) -> Report {
    let line = if is_zero_oid(new) {
        format!("{refname} is protected by {by}: deleting it is refused")
    } else {
        let current = current.map_or_else(|| "nothing".to_string(), Oid::to_string);
        format!(
            "{refname} is protected by {by}: moving it from {current} to {new} is not a fast-forward, so nothing \
             moved"
        )
    };
    let next = format!("find what moved {refname} with ccwuji log --ref {refname}, then repeat");
    landing_refusal(verb, vec![line], "whoever publishes this repository", next)
}
