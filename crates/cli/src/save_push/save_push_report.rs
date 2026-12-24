use super::{push_fields, PushAnswer, PushFacts, PushRun};
use crate::join::finished_move_part;
use crate::report::Report;
use crate::save::save_report;

const SAVE_FIELDS: [&str; 6] = ["finished_move_from", "finished_move_to", "written", "change_id", "refused", "cap"];

pub fn save_push_report(answer: &PushAnswer, run: &PushRun, done_next: &str) -> Report {
    let (mut lines, mut fields) = match &run.local {
        Some(local) => {
            let saved = save_report(
                &local.saved,
                local.formatted.as_ref(),
                local.finished.as_ref(),
                local.moved.as_deref(),
                None,
            );
            let kept: Vec<_> =
                SAVE_FIELDS.iter().filter_map(|name| saved.fields.iter().find(|(key, _)| key == name).cloned()).collect();
            (saved.lines, kept)
        }
        None => (finished_move_part(run.finished.as_ref()).0, Vec::new()),
    };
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
