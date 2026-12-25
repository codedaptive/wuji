//! squash_pick_report: the refusal of a landing verb whose change ID names no squash ref, or more than one.

use wuji_types::ChangeId;

use super::{landing_refusal, SquashPick};
use verbs::report::Report;

const OWNER: &str = "the zones' squash refs";

pub fn squash_pick_report(verb: &str, change: &ChangeId, pick: &SquashPick) -> Option<Report> {
    match pick {
        SquashPick::One { .. } => None,
        SquashPick::Missing => Some(landing_refusal(
            verb,
            vec![format!(
                "no squash at refs/wuji/squash/* or refs/wuji/request-squash/*/* carries change ID {change}"
            )],
            OWNER,
            "make the change's squash with ccwuji squash <zone> --actor <name>, then repeat the same command"
                .to_string(),
        )),
        SquashPick::Several { refnames } => Some(landing_refusal(
            verb,
            vec![format!("change ID {change} is carried by more than one squash ref: {}", refnames.join(", "))],
            OWNER,
            format!("name the squash by its commit instead: ccwuji {verb} <commit> --actor <name>"),
        )),
    }
}
