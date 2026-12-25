use verbs::report::Report;
use wuji_types::{FormatterRun, SaveOutcome};

use super::saved_report;
use crate::join::{finished_move_part, PendingMove};

pub(crate) fn checkout_save_report(
    branch: &str,
    outcome: &SaveOutcome,
    formatted: Option<&FormatterRun>,
    finished: Option<&PendingMove>,
    moved: Option<&str>,
) -> Report {
    let lines = finished
        .map(|left| format!("the folder stands at {branch}'s tip, where a join moved it: {} -> {}", left.old, left.new))
        .into_iter()
        .collect();
    let (_, fields) = finished_move_part(finished);
    let written = format!("saved commit {} on {branch}", outcome.commit);
    saved_report(outcome, formatted, (lines, fields), moved, written, "ccwuji join")
}
