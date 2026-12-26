//! The report of a `ccwuji join` that ran to an answer.

use wuji_types::BaseJoinAnswer;

use super::base_answer_part::base_answer_part;
use super::{moved_before, save_part, JoinOutcome};
use verbs::report::{failure_report, OutValue, Report};
use verbs::request_base::as_zone_lines;
use verbs::zone_folder_move::followed_folder_note;

const VERB: &str = "join";

pub fn join_report(outcome: &JoinOutcome) -> Report {
    let moved = moved_before(outcome.save.written, outcome.snapshot_written, &outcome.request_ref);
    let Some(answer) = base_answer_part(&outcome.answer, &outcome.request_ref, moved.as_deref()) else {
        let what = match outcome.answer {
            BaseJoinAnswer::PartnersConflicted { .. } => "join answered partners-conflicted, which is a refusal",
            BaseJoinAnswer::NothingToJoin { .. } => "join answered nothing-to-join, which is a refusal",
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
