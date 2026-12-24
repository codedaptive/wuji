//! absorb_join_refusal: the report of an error from join's absorb (SPEC-cli 02, "ccwuji absorb").
//! absorb_join_refusal_tests covers each arm.

use oplog::OplogError;
use wuji_types::{JoinError, JoinRunError};

use super::absorb_report::SAVE_NEXT;
use super::short_id;
use crate::join::join_signing_report;
use crate::lock::lock_report;
use crate::report::{failure_report, with_moved_first, ExitCode, Report};

/// A missing zone, and a zone ref moved sideways (the op log's Protected), are exit 3 "refused", owner the zone
/// coordinator, next "ask the zone coordinator". A missing request, and a request commit replay cannot take (a merge,
/// a root, no author date), are exit 3 "refused", owner this request, next `ccwuji save "<sentence>"`. A refusal's
/// line is `<what>, so absorb rewrites nothing; nothing moved`, OwnMerge's form, with the full ref name and a commit
/// as its short_id (12 hex digits). The op log's own lock not taken (its Lock) is lock_report's under absorb: busy,
/// exit 4, naming the holder. A commit that could not be signed is join_signing_report's under absorb. Anything else
/// (OpFailed included) is failure_report under absorb. `moved` (moved_before's line), when given, is the first line
/// of any of these reports.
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
            (REQUEST, format!("commit {} of this request has more than one parent", short_id(id)))
        }
        JoinRunError::Replay(JoinError::RootCommit(id)) => {
            (REQUEST, format!("commit {} of this request has no parent", short_id(id)))
        }
        JoinRunError::Replay(JoinError::EmptyAuthorDate(id)) => {
            (REQUEST, format!("commit {} of this request has an empty author date", short_id(id)))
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
