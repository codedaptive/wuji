//! The lines, fields, exit, outcome and next step a join on a request's recorded base gives its report.
//! Shell API: join_report calls it.

use wuji_types::{BaseJoinAnswer, JoinAnswer, Oid};

use super::{answer_part, rebased_onto_merge_line, then_moved, AnswerPart};
use verbs::report::{ExitCode, OutValue};
use verbs::request_base::recorded_base_of;

use crate::request_base::partners_json;

pub(crate) fn base_answer_part(answer: &BaseJoinAnswer, request_ref: &str, moved: Option<&str>) -> Option<AnswerPart> {
    Some(match answer {
        BaseJoinAnswer::Plain(plain) => return answer_part(plain, request_ref, moved),
        BaseJoinAnswer::Rebased { from, to, base, .. } if base.partners.is_empty() => {
            let plain = JoinAnswer::Rebased {
                request_ref: request_ref.to_string(),
                from: from.clone(),
                to: to.clone(),
                folder_tree: None,
            };
            return answer_part(&plain, request_ref, moved);
        }
        BaseJoinAnswer::ZoneJoined { zone_ref, from, request_from, to, .. } => AnswerPart {
            lines: vec![format!(
                "joined: {}; {request_ref} moved from {request_from} to {to} and the folder moved with it{}",
                zone_move(zone_ref, from, to),
                then_moved(moved)
            )],
            fields: vec![
                text("zone_ref", zone_ref),
                text("from", from),
                text("to", to),
                text("request_from", request_from),
            ],
            exit: ExitCode::Done,
            outcome: "joined",
            next: "wait for the zone's tests",
        },
        BaseJoinAnswer::Rebased { from, to, base, .. } => AnswerPart {
            lines: vec![
                rebased_onto_merge_line(request_ref, from, to, &base.base, moved),
                "the unit tests must run again on the new merge".to_string(),
            ],
            fields: vec![
                text("from", from),
                text("to", to),
                text("base", &base.base),
                ("partners".to_string(), OutValue::Raw(partners_json(&recorded_base_of(base).partners))),
            ],
            exit: ExitCode::Done,
            outcome: "rebased",
            next: "run the unit tests, then ccwuji join",
        },
        BaseJoinAnswer::PartnersConflicted { .. } => return None,
    })
}

/// The zone half of ZoneJoined's line. `from == to` only when the request had no commits of its own and the zone had
/// not moved, so join left the zone where it was: "moved from X to X" would claim a move that did not happen.
fn zone_move(zone_ref: &str, from: &Oid, to: &Oid) -> String {
    if from == to {
        return format!("{zone_ref} stays at {to}: the request has no commits of its own");
    }
    format!("{zone_ref} moved from {from} to {to}, taking only the request's own commits")
}

fn text(name: &str, value: impl ToString) -> (String, OutValue) {
    (name.to_string(), OutValue::Text(value.to_string()))
}
