use wuji_types::JoinAnswer;

use super::{files_written_part, ResolveOutcome};
use crate::join::{answer_part, finished_move_part, moved_before, not_replayed_part, rebased_onto_merge_line};
use verbs::report::{failure_report, Holder, OutValue, Report};

const VERB: &str = "resolve";

pub fn resolve_report(outcome: &ResolveOutcome) -> Report {
    let moved = moved_before(false, outcome.snapshot_written, &outcome.request_ref);
    let answered = answer_part(&outcome.answer, &outcome.request_ref, moved.as_deref(), Holder::Request);
    let mut part = match (&outcome.answer, answered) {
        (JoinAnswer::FilesWritten { commit, files, skipped, gitlinks }, _) => {
            files_written_part(commit, files, skipped, gitlinks, moved.as_deref())
        }
        (JoinAnswer::Rebased { .. } | JoinAnswer::Conflicted { .. }, Some(part)) => part,
        _ => return failure_report(VERB, "join resolve answered joined, which it never gives"),
    };
    if let (JoinAnswer::Rebased { from, to, .. }, Some(merge), Some(first)) =
        (&outcome.answer, &outcome.kept_merge, part.lines.first_mut())
    {
        *first = rebased_onto_merge_line(&outcome.request_ref, from, to, merge, moved.as_deref());
    }
    if matches!(outcome.answer, JoinAnswer::Rebased { .. }) {
        part.fields.push(("snapshot_ref".to_string(), OutValue::Text(outcome.snapshot_ref.clone())));
        part.fields.push(("snapshot_commit".to_string(), OutValue::Text(outcome.snapshot_commit.to_string())));
    }
    let (mut lines, not_replayed) = match &outcome.answer {
        JoinAnswer::Rebased { not_replayed, .. } | JoinAnswer::Conflicted { not_replayed, .. } => {
            not_replayed_part(not_replayed)
        }
        _ => (Vec::new(), None),
    };
    let (finished_lines, mut fields) = finished_move_part(outcome.finished_move.as_ref());
    lines.extend(finished_lines);
    lines.extend(part.lines);
    fields.push(("request_ref".to_string(), OutValue::Text(outcome.request_ref.clone())));
    fields.extend(not_replayed);
    fields.extend(part.fields);
    Report {
        verb: VERB.to_string(),
        exit: part.exit,
        outcome: part.outcome.to_string(),
        lines,
        owner: None,
        next: part.next.to_string(),
        fields,
    }
}
