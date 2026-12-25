use verbs::report::Report;
use wuji_types::{FormatterRun, SaveOutcome};

use super::saved_report;
use crate::join::{finished_move_part, PendingMove};

pub fn save_report(
    outcome: &SaveOutcome,
    formatted: Option<&FormatterRun>,
    finished: Option<&PendingMove>,
    moved: Option<&str>,
    attempt_next: Option<&str>,
) -> Report {
    let (branch, next) = attempt_next.map_or(("the request's branch", "ccwuji join"), |next| ("the try branch", next));
    let change_id = outcome.change_id.as_ref().map_or("none".to_string(), ToString::to_string);
    let written = format!("saved commit {} on {branch}, change ID {change_id}", outcome.commit);
    saved_report(outcome, formatted, finished_move_part(finished), moved, written, next)
}
