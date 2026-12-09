//! The report of a `ccwuji join` that ran to an answer.

use ::join::BaseJoinAnswer;

use super::{base_answer_part, moved_before, save_part, JoinOutcome};
use crate::report::{failure_report, OutValue, Report};
use crate::request_base::as_zone_lines;
use crate::zone_folder_move::zone_folder_not_moved;

const VERB: &str = "join";

/// Lines: save_part's, then as_zone_lines' (each request partner read as its zone's tip), then base_answer_part's,
/// told by moved_before what the save (the request branch) and the snapshot (its ref) moved before the join.
/// Fields: request_ref, save_part's, then base_answer_part's, then `as_zone` [{zone, request, why}] only when a
/// partner was read so. Exit, outcome and next are base_answer_part's, but when the zone folder the join moved the
/// zone branch under was not moved (zone_folder_not_moved), its line follows the answer's lines, owner is the zone's
/// coordinator and next is that line's next. FilesWritten, which only resolve gives, and
/// PartnersConflicted, which run_join reports through partners_conflicted_report, are failure_report.
pub fn join_report(outcome: &JoinOutcome) -> Report {
    let moved = moved_before(outcome.save.written, outcome.snapshot_written, &outcome.request_ref);
    let Some(answer) = base_answer_part(&outcome.answer, &outcome.request_ref, moved.as_deref()) else {
        let what = match outcome.answer {
            BaseJoinAnswer::PartnersConflicted { .. } => "join answered partners-conflicted, which is a refusal",
            _ => "join answered files-written, which only resolve gives",
        };
        return failure_report(VERB, what);
    };
    let (mut lines, saved) = save_part(&outcome.save, outcome.finished_move.as_ref());
    lines.extend(as_zone_lines(&outcome.as_zone));
    lines.extend(answer.lines);
    let not_moved = outcome.zone_folder.as_ref().and_then(|folder| zone_folder_not_moved(&outcome.zone, folder));
    let (owner, next) = match not_moved {
        Some((line, next)) => {
            lines.push(line);
            (Some("the zone's coordinator".to_string()), next)
        }
        None => (None, answer.next.to_string()),
    };
    let mut fields = vec![("request_ref".to_string(), OutValue::Text(outcome.request_ref.clone()))];
    fields.extend(saved);
    fields.extend(answer.fields);
    if !outcome.as_zone.is_empty() {
        let text = |value: &str| OutValue::Text(value.to_string());
        let entries = outcome.as_zone.iter().map(|entry| {
            OutValue::Object(vec![
                ("zone".to_string(), text(&entry.zone)),
                ("request".to_string(), text(&entry.request)),
                ("why".to_string(), text(&entry.why)),
            ])
        });
        fields.push(("as_zone".to_string(), OutValue::List(entries.collect())));
    }
    Report {
        verb: VERB.to_string(),
        exit: answer.exit,
        outcome: answer.outcome.to_string(),
        lines,
        owner,
        next,
        fields,
    }
}
