use verbs::report::{failure_report, OutValue, Report};
use wuji_types::{BaseJoinAnswer, JoinAnswer, Oid, RequestBase};

use super::{files_written_part, ResolveOutcome};
use crate::join::{checkout_answer_part, finished_move_part, moved_before, not_replayed_part};

const VERB: &str = "resolve";

pub(crate) fn checkout_resolve_report(outcome: &ResolveOutcome, branch: &str, parent: &str, onto: &Oid) -> Report {
    let moved = moved_before(false, outcome.snapshot_written, &outcome.request_ref);
    let moved = moved.as_deref();
    let none: &[Oid] = &[];
    let (part, left_out) = match &outcome.answer {
        JoinAnswer::FilesWritten { commit, files, skipped, gitlinks } => {
            (Some(files_written_part(commit, files, skipped, gitlinks, moved)), none)
        }
        JoinAnswer::Rebased { request_ref, from, to, not_replayed, .. } => {
            let rebased = BaseJoinAnswer::Rebased {
                request_ref: request_ref.clone(),
                from: from.clone(),
                to: to.clone(),
                base: RequestBase { base: onto.clone(), partners: Vec::new() },
            };
            (checkout_answer_part(&rebased, branch, parent, moved), &not_replayed[..])
        }
        JoinAnswer::Conflicted { not_replayed, .. } => {
            let conflicted = BaseJoinAnswer::Plain(outcome.answer.clone());
            (checkout_answer_part(&conflicted, branch, parent, moved), &not_replayed[..])
        }
        JoinAnswer::Joined { .. } | JoinAnswer::FastForwarded { .. } => (None, none),
    };
    let Some(part) = part else {
        return failure_report(VERB, "join resolve answered joined, which it never gives");
    };
    let (mut lines, not_replayed) = not_replayed_part(left_out);
    let (finished_lines, finished) = finished_move_part(outcome.finished_move.as_ref());
    lines.extend(finished_lines);
    lines.extend(part.lines);
    let text = |name: &str, value: String| (name.to_string(), OutValue::Text(value));
    let mut fields = vec![text("branch", branch.to_string()), text("parent", parent.to_string())];
    fields.extend(finished);
    fields.extend(not_replayed);
    fields.extend(part.fields);
    if matches!(outcome.answer, JoinAnswer::Rebased { .. }) {
        fields.push(text("snapshot_ref", outcome.snapshot_ref.clone()));
        fields.push(text("snapshot_commit", outcome.snapshot_commit.to_string()));
    }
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
