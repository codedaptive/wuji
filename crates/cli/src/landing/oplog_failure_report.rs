//! The report of a landing or backup verb whose op log read or write failed. land_error_report, squash_error_report,
//! withdraw_error_report and backup/backup_error_report call it for their Oplog arm.
//!
//! It is the one exception to those reports' rule that gitio's and oplog's Display texts are never printed: for a
//! git failure in the op log it prints the GitError's args, exit code and first stderr line (its fields, not its
//! Display), since a git run that failed in the op log otherwise reads as an unreadable op log.

use oplog::OplogError;

use crate::report::{failure_report, Report};

/// - Git: failure_report "git failed inside the op log", then the line `git <args> exited <code>:
///   <stderr's first line, trimmed>`, the code written "with no exit code" when git gave none.
/// - Every other variant: failure_report "the op log could not be read or written".
///
/// Exit 5, outcome "failed", no owner, next "repeat the same command", no fields. It says nothing about what
/// moved or whether an op's intent was left open: that depends on which of the op log's git runs failed, which
/// the error does not say.
pub(crate) fn oplog_failure_report(verb: &str, error: &OplogError) -> Report {
    let OplogError::Git(git) = error else {
        return failure_report(verb, "the op log could not be read or written");
    };
    let code = git.code.map_or_else(|| "with no exit code".to_string(), |code| code.to_string());
    let stderr = git.stderr.lines().next().unwrap_or("").trim();
    let mut report = failure_report(verb, "git failed inside the op log");
    report.lines.push(format!("git {} exited {code}: {stderr}", git.args.join(" ")));
    report
}
