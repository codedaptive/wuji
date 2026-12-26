use wuji_types::WithdrawAnswer;

use verbs::report::{next_word, partner_label, ExitCode, OutValue, Report};

pub fn withdraw_report(zone: &str, request: Option<&str>, answer: &WithdrawAnswer) -> Report {
    let (squash_ref, whose, squash_next) = match request {
        None => (
            format!("refs/wuji/squash/{zone}"),
            format!("zone {zone}"),
            format!(
                "ccwuji squash {} --actor <name> makes a new squash, with a new change ID, when the zone is ready for \
                 review",
                next_word(zone)
            ),
        ),
        Some(request) => (
            format!("refs/wuji/request-squash/{zone}/{request}"),
            partner_label(zone, Some(request)),
            format!(
                "ccwuji squash {} --only {} --actor <name> makes a new squash, with a new change ID, when the request \
                 is ready for review",
                next_word(zone),
                next_word(request)
            ),
        ),
    };
    let (outcome, lines, next, withdrawn, change_id) = match answer {
        WithdrawAnswer::Withdrawn { commit, change_id } => {
            let change = change_id.as_ref().map_or("no change ID".to_string(), |id| format!("change {id}"));
            (
                "withdrawn",
                vec![
                    format!("withdrew {whose}'s squash: commit {commit} ({change})"),
                    format!("{squash_ref} is deleted; no other ref moved"),
                ],
                squash_next,
                OutValue::Text(commit.to_string()),
                change_id.as_ref().map_or(OutValue::Null, |id| OutValue::Text(id.to_string())),
            )
        }
        WithdrawAnswer::Absent => (
            "nothing-to-withdraw",
            vec![format!("{whose} has no squash at {squash_ref}; nothing was written")],
            "nothing to do".to_string(),
            OutValue::Null,
            OutValue::Null,
        ),
    };
    let mut fields = vec![
        ("zone".to_string(), OutValue::Text(zone.to_string())),
        ("withdrawn".to_string(), withdrawn),
        ("change_id".to_string(), change_id),
    ];
    fields.extend(request.map(|request| ("request".to_string(), OutValue::Text(request.to_string()))));
    Report {
        verb: "withdraw".to_string(),
        exit: ExitCode::Done,
        outcome: outcome.to_string(),
        lines,
        owner: None,
        next,
        fields,
    }
}
