use super::{push_fields, save_step_part, PushFacts, PushRun};
use crate::push_answer::PushAnswer;
use verbs::report::Report;

pub fn save_push_report(answer: &PushAnswer, run: &PushRun, done_next: &str) -> Report {
    let (mut lines, mut fields) =
        save_step_part(run.local.as_ref(), run.finished.as_ref(), run.checkout.as_deref());
    if !run.unsaved.is_empty() {
        lines.push(format!("not saved, so not pushed: {}", run.unsaved.join(", ")));
    }
    lines.extend(answer.lines.iter().cloned());
    fields.extend(push_fields(&PushFacts {
        saved: run.local.as_ref().map(|local| local.saved.saved.clone()).unwrap_or_default(),
        commit: Some(run.tip.clone()),
        remote: Some(run.remote.clone()),
        refname: Some(run.refname.clone()),
        remote_commit: answer.remote_commit.clone(),
        unsaved: run.unsaved.clone(),
        kept: answer.kept.clone(),
        reason: answer.reason.clone(),
    }));
    Report {
        verb: "save-push".to_string(),
        exit: answer.exit,
        outcome: answer.outcome.clone(),
        lines,
        owner: answer.owner.clone(),
        next: answer.next.clone().unwrap_or_else(|| done_next.to_string()),
        fields,
    }
}
