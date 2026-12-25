use verbs::report::{OutValue, Report};
use wuji_types::SaveOutcome;

use crate::join::{save_part, AnswerPart, PendingMove};

pub(crate) fn checkout_join_report(
    branch: &str,
    parent: &str,
    save: &SaveOutcome,
    finished: Option<&PendingMove>,
    answer: AnswerPart,
    not_followed: Vec<String>,
) -> Report {
    let (mut lines, saved) = save_part(save, finished);
    lines.extend(answer.lines);
    lines.extend(not_followed);
    let mut fields = vec![
        ("branch".to_string(), OutValue::Text(branch.to_string())),
        ("parent".to_string(), OutValue::Text(parent.to_string())),
    ];
    fields.extend(saved);
    fields.extend(answer.fields);
    Report {
        verb: "join".to_string(),
        exit: answer.exit,
        outcome: answer.outcome.to_string(),
        lines,
        owner: None,
        next: answer.next.to_string(),
        fields,
    }
}
