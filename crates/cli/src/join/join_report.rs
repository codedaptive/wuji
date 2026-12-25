//! The report of a `ccwuji join` that ran to an answer.

use wuji_types::BaseJoinAnswer;

use super::{base_answer_part, moved_before, save_part, JoinOutcome};
use verbs::report::{failure_report, OutValue, Report};
use verbs::request_base::as_zone_lines;
use verbs::zone_folder_move::followed_folder_note;

const VERB: &str = "join";

/// Lines: save_part's, then as_zone_lines' (each request partner read as its zone's tip), then base_answer_part's,
/// told by moved_before what the save (the request branch) and the snapshot (its ref) moved before the join.
/// Fields: request_ref, save_part's, then base_answer_part's, then `as_zone` [{zone, request, why}] only when a
/// partner was read so. Exit, outcome and next are base_answer_part's; when followed_folder_note gives a line for the
/// zone folder the join followed, it follows the answer's lines, and when it also gives a next (the folder was not
/// moved), owner is the zone's coordinator and next is that next. FilesWritten, which only resolve gives, and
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
    let note = outcome.zone_folder.as_ref().and_then(|folder| followed_folder_note(&outcome.zone, folder));
    let (owner, next) = match note {
        Some((line, Some(next))) => {
            lines.push(line);
            (Some("the zone's coordinator".to_string()), next)
        }
        Some((line, None)) => {
            lines.push(line);
            (None, answer.next.to_string())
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
