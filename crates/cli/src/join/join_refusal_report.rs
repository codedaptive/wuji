//! The report of a join that join_on_base_with_settling refused, also given a release_partners_settling refusal
//! (run_folder_release) and a resolve refusal through resolve_refusal_report; a signing failure goes to
//! join_signing_report.

use ::join::{JoinError, JoinRunError};
use oplog::OplogError;

use super::join_signing_report;
use crate::lock::lock_report;
use crate::report::{failure_report, with_moved_first, ExitCode, Report};

/// A refusal the caller can act on is exit 3 "refused": the error's text, who owns the fix and the next step. A
/// missing zone, and a zone moved sideways during the join (the op log's Protected), are the zone coordinator's; a
/// missing or unrelated request, a conflicted path that is not UTF-8, and a request commit replay cannot take (a
/// merge, a root, no author date) are this request's. The op log's own lock not taken (its Lock) is lock_report's:
/// busy, exit 4, naming the holder. A commit that could not be signed is join_signing_report's under `verb`. Anything
/// else (git, the op log, a state file) is failure_report. `moved` (moved_before's line), when given, is the first
/// line of any of these reports: it names the refs the save or snapshot before the join moved, ahead of join's own
/// text, whose "join moved no ref" speaks for the join step alone. Every report is under `verb` (join, or resolve and
/// folder, whose steps run a join); the other nexts name ccwuji join.
pub fn join_refusal_report(verb: &str, error: &JoinRunError, moved: Option<&str>) -> Report {
    if let Some(report) = join_signing_report(verb, error, moved) {
        return report;
    }
    let report = refusal(error);
    Report { verb: verb.to_string(), lines: with_moved_first(moved, report.lines), ..report }
}

/// The report for `error` alone.
fn refusal(error: &JoinRunError) -> Report {
    const REQUEST: &str = "this request";
    const COORDINATOR: &str = "the zone's coordinator";
    let (owner, next) = match error {
        JoinRunError::ZoneMissing(_) => (COORDINATOR, "have the zone made, then ccwuji join".to_string()),
        JoinRunError::Oplog(OplogError::Protected { refname, .. }) => {
            (COORDINATOR, format!("ask the zone's coordinator why {refname} moved, then ccwuji join"))
        }
        JoinRunError::Oplog(OplogError::Lock(lock)) => return lock_report("join", lock),
        JoinRunError::RequestMissing(_) => (REQUEST, "make the request folder again, then ccwuji join".to_string()),
        JoinRunError::Unrelated { .. } => (REQUEST, "cut the request again from the zone".to_string()),
        JoinRunError::StatePath(_) => (REQUEST, "rename that file to a UTF-8 name, then ccwuji join".to_string()),
        JoinRunError::Replay(JoinError::MergeCommit(_) | JoinError::RootCommit(_) | JoinError::EmptyAuthorDate(_)) => (
            REQUEST,
            "rewrite the request's commits as one-parent commits with author dates, then ccwuji join".to_string(),
        ),
        _ => return failure_report("join", &error.to_string()),
    };
    Report {
        verb: "join".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![error.to_string()],
        owner: Some(owner.to_string()),
        next,
        fields: Vec::new(),
    }
}
