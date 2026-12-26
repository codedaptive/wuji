use std::path::Path;

use wuji_types::{JoinError, JoinRunError, OplogError};

use super::{fresh_replay, join_run_git_error, join_signing_report};
use verbs::lock::lock_report;
use verbs::report::{failure_report, git_folder_gone, with_moved_first, ExitCode, Holder, Report};

pub fn join_refusal_report(
    verb: &str,
    error: &JoinRunError,
    moved: Option<&str>,
    holder: Holder,
    own: Option<&Path>,
) -> Report {
    let gone = own
        .zip(join_run_git_error(error))
        .and_then(|(own, git)| git_folder_gone(verb, git, own, with_moved_first(moved, Vec::new())));
    if let Some(report) = gone {
        return report;
    }
    if let Some(report) = join_signing_report(verb, error, moved) {
        return report;
    }
    let report = refusal(error, holder);
    Report { verb: verb.to_string(), lines: with_moved_first(moved, report.lines), ..report }
}

fn refusal(error: &JoinRunError, holder: Holder) -> Report {
    const COORDINATOR: &str = "the zone's coordinator";
    let mut fields = Vec::new();
    let (owner, next) = match error {
        JoinRunError::ZoneMissing(_) => (COORDINATOR, "have the zone made, then ccwuji join".to_string()),
        JoinRunError::Oplog(OplogError::Protected { refname, .. }) => {
            (COORDINATOR, format!("ask the zone's coordinator why {refname} moved, then ccwuji join"))
        }
        JoinRunError::Oplog(OplogError::Lock(lock)) => return lock_report("join", lock),
        JoinRunError::RequestMissing(_) => (holder.owner(), "make the request folder again, then ccwuji join".to_string()),
        JoinRunError::Unrelated { .. } => (holder.owner(), "cut the request again from the zone".to_string()),
        JoinRunError::StatePath(_) => (holder.owner(), "rename that file to a UTF-8 name, then ccwuji join".to_string()),
        JoinRunError::Replay(JoinError::MergeCommit(_) | JoinError::RootCommit(_) | JoinError::EmptyAuthorDate(_)) => (
            holder.owner(),
            "rewrite the request's commits as one-parent commits with author dates, then ccwuji join".to_string(),
        ),
        JoinRunError::Replay(JoinError::PausedOffLine { tip, .. }) => {
            let (next, field) = fresh_replay(tip, None, "ccwuji join");
            fields.push(field);
            (holder.owner(), next)
        }
        _ => return failure_report("join", &error.to_string()),
    };
    let line = match error {
        JoinRunError::Replay(paused @ JoinError::PausedOffLine { .. }) => paused.to_string(),
        _ => error.to_string(),
    };
    Report {
        verb: "join".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![line],
        owner: Some(owner.to_string()),
        next,
        fields,
    }
}
