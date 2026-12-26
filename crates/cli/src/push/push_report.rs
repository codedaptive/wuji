use verbs::report::{OutValue, Report};
use wuji_types::Oid;

use crate::push_answer::PushAnswer;

pub fn push_report(answer: &PushAnswer, branch: &str, tip: &Oid, remote: &str, refname: &str) -> Report {
    Report {
        verb: "push".into(),
        exit: answer.exit,
        outcome: answer.outcome.clone(),
        lines: answer.lines.clone(),
        owner: answer.owner.clone(),
        next: answer.next.clone().unwrap_or_else(|| "nothing to do".into()),
        fields: vec![
            ("branch".into(), OutValue::Text(branch.into())),
            ("commit".into(), OutValue::Text(tip.to_string())),
            ("remote".into(), OutValue::Text(remote.into())),
            ("ref".into(), OutValue::Text(refname.into())),
            (
                "remote_commit".into(),
                answer.remote_commit.as_ref().map_or(OutValue::Null, |id| OutValue::Text(id.to_string())),
            ),
            ("reason".into(), answer.reason.clone().map_or(OutValue::Null, OutValue::Text)),
        ],
    }
}
