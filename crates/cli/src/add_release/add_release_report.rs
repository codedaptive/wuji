use std::iter::once;

use super::{add_release_fields, add_release_next, outcome_exit, outcome_word, release_plan_lines, worst_outcome};
use super::{ReleaseOutcome, ReleaseView};
use verbs::report::Report;

pub(crate) fn add_release_report(view: &ReleaseView) -> Report {
    let outcomes = once(view.outcome).chain(view.stores.iter().filter_map(|store| store.result)).collect::<Vec<_>>();
    let worst = worst_outcome(&outcomes).unwrap_or(view.outcome);
    let mut lines = release_plan_lines(view);
    let mut said = view.said.iter().cloned();
    let push = matches!(view.outcome, ReleaseOutcome::PushFailed | ReleaseOutcome::PushRefused);
    if !push {
        lines.extend(said.next());
    }
    lines.extend(view.policy_note.iter().cloned());
    if !view.line_whole_at_read {
        lines.extend(view.guarded_on.iter().map(|remote| {
            format!(
                "a guarded branch on {remote} may have changed after the push began: read the line with ccwuji \
                 releases before treating it as whole"
            )
        }));
    }
    if push {
        lines.extend(said.next());
    }
    lines.extend(view.reason.iter().cloned());
    lines.extend(view.other_pushes.iter().flat_map(|(_, pair)| pair).cloned());
    lines.extend(said);
    let reason = if worst == view.outcome {
        view.reason.as_deref()
    } else {
        view.other_pushes.iter().find(|(result, _)| *result == worst).map(|(_, pair)| pair[1].as_str())
    };
    Report {
        verb: "add-release".to_string(),
        exit: outcome_exit(worst),
        outcome: outcome_word(worst).to_string(),
        lines,
        owner: None,
        next: add_release_next(view, worst),
        fields: add_release_fields(view, reason),
    }
}
