//! restore_failed_report: the report of `ccwuji undo` when join's put_back_resolutions or restore_join_state refused
//! after the oplog undo had already moved the ref. Its next step is ccwuji undo, except for a recorded value that
//! cannot be read back, whose cause never goes: then it is to ask the zone's coordinator.
//! restore_failed_report_tests covers each refusal, running restore_why, which is pure on those errors, inside.
//! The Git case, a_git_failure_is_a_refusal_too, runs gitio's GitError Display there too.

use wuji_types::JoinRunError;

use super::{ask_coordinator_next, restore_why};
use crate::report::{ExitCode, OutValue, Report};

/// Every error is exit 3 "refused": op `undone_op` was undone by op `undo_op` but the paused join was not put back,
/// then the why lines. The next step is ccwuji undo, whose repeat runs the put-back and the restore again, except
/// for RecordedStateCorrupt: a recorded value that cannot be read back never becomes readable, so a repeat would
/// refuse again, and the next step is to ask the zone's coordinator whether op `undone_op` must still be undone.
pub fn restore_failed_report(error: &JoinRunError, undone_op: &str, undo_op: &str) -> Report {
    let mut lines = vec![format!("op {undone_op} was undone by op {undo_op}; the paused join was not put back")];
    lines.extend(restore_why(error));
    let next = if matches!(error, JoinRunError::RecordedStateCorrupt { .. }) {
        ask_coordinator_next(undone_op)
    } else {
        "ccwuji undo".to_string()
    };
    Report {
        verb: "undo".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines,
        owner: None,
        next,
        fields: vec![
            ("undone_op".to_string(), OutValue::Text(undone_op.to_string())),
            ("undo_op".to_string(), OutValue::Text(undo_op.to_string())),
        ],
    }
}
