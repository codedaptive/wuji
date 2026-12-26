use wuji_types::JoinRunError;

use super::{ask_coordinator_next, restore_why};
use verbs::report::{ExitCode, Holder, OutValue, Report};

pub fn restore_failed_report(error: &JoinRunError, undone_op: &str, undo_op: &str, holder: Holder) -> Report {
    let mut lines = vec![format!("op {undone_op} was undone by op {undo_op}; the paused join was not put back")];
    lines.extend(restore_why(error));
    let next = if matches!(error, JoinRunError::RecordedStateCorrupt { .. }) {
        ask_coordinator_next(undone_op, holder)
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
