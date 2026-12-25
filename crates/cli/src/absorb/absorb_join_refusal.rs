use wuji_types::{JoinError, JoinRunError, OplogError};

use super::absorb_report::SAVE_NEXT;
use crate::join::join_signing_report;
use verbs::lock::lock_report;
use verbs::report::{failure_report, with_moved_first, ExitCode, Report};

pub(crate) fn absorb_join_refusal(error: &JoinRunError, moved: Option<&str>) -> Report {
    if let Some(report) = join_signing_report("absorb", error, moved) {
        return report;
    }
    let report = refusal(error);
    Report { lines: with_moved_first(moved, report.lines), ..report }
}

/// The report for `error` alone.
fn refusal(error: &JoinRunError) -> Report {
    const COORDINATOR: (&str, &str) = ("the zone coordinator", "ask the zone coordinator");
    const REQUEST: (&str, &str) = ("this request", SAVE_NEXT);
    let ((owner, next), what) = match error {
        JoinRunError::ZoneMissing(zone) => (COORDINATOR, format!("zone ref {zone} does not exist")),
        JoinRunError::Oplog(OplogError::Protected { refname, by, .. }) => {
            (COORDINATOR, format!("{refname} is protected by {by}"))
        }
        JoinRunError::Oplog(OplogError::Lock(lock)) => return lock_report("absorb", lock),
        JoinRunError::RequestMissing(request) => (REQUEST, format!("request ref {request} does not exist")),
        JoinRunError::Replay(JoinError::MergeCommit(id)) => {
            (REQUEST, format!("commit {} of this request has more than one parent", id.short_id()))
        }
        JoinRunError::Replay(JoinError::RootCommit(id)) => {
            (REQUEST, format!("commit {} of this request has no parent", id.short_id()))
        }
        JoinRunError::Replay(JoinError::EmptyAuthorDate(id)) => {
            (REQUEST, format!("commit {} of this request has an empty author date", id.short_id()))
        }
        _ => return failure_report("absorb", &error.to_string()),
    };
    Report {
        verb: "absorb".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![format!("{what}, so absorb rewrites nothing; nothing moved")],
        owner: Some(owner.to_string()),
        next: next.to_string(),
        fields: Vec::new(),
    }
}
