use land::Promoted;
use wuji_types::Oid;

use super::VERB;
use crate::report::{ExitCode, OutValue, Report};

pub(super) fn promoted_report(answer: &Promoted, branch: &str, remote: &str) -> Report {
    let (outcome, line, from, to, pushed) = match answer {
        Promoted::Moved { from, to, pushed } => {
            let end = if *pushed { "pushed".into() } else { format!("already on {remote}") };
            let line = format!("{branch} moved from {} to {to} and {end}", previous(from));
            ("promoted", line, from.as_ref(), to, *pushed)
        }
        Promoted::Pushed { from, to } => (
            "pushed",
            format!("{branch} already holds {to} here; pushed to {remote} from {}", previous(from)),
            from.as_ref(),
            to,
            true,
        ),
        Promoted::Held { to } => (
            "held",
            format!("{branch} already holds {to}, here and on {remote}; nothing moved or pushed"),
            Some(to),
            to,
            false,
        ),
    };
    Report {
        verb: VERB.into(),
        exit: ExitCode::Done,
        outcome: outcome.into(),
        lines: vec![line],
        owner: None,
        next: "nothing to do".into(),
        fields: vec![
            ("branch".into(), OutValue::Text(branch.into())),
            ("from".into(), from.map_or(OutValue::Null, |oid| OutValue::Text(oid.to_string()))),
            ("to".into(), OutValue::Text(to.to_string())),
            ("pushed".into(), OutValue::Bool(pushed)),
        ],
    }
}

fn previous(from: &Option<Oid>) -> String {
    from.as_ref().map_or_else(|| "nothing".into(), Oid::to_string)
}
