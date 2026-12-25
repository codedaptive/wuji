//! The report of a `ccwuji squash --fix` or `--without` that land's squash_part_with_commit_hooks_settling answered.

use wuji_types::{SquashAnswer, SquashPart, SquashPartAnswer};

use super::{squash_part_refusal_report, squash_report};
use verbs::report::{OutValue, Report};

/// - Squashed: as squash_report reports the squash, plus the field `zone_move` (null: the zone did not move); Made
///   and Same also carry the part's line after squash_report's lines: `folded <request> into <change ID>` for a fix,
///   `held back <request>, ...` for the requests held back.
/// - Reordered: as squash_report reports a Made squash, with the part's line, then the line that zone/<zone> moved
///   from its old tip to its new one (the fix now sits on the squash's source, or the held work above it), and
///   `zone_move` the object {old, new}. The field `zone` stays the zone's name.
/// - Every other answer moved nothing: squash_part_refusal_report.
pub fn squash_part_report(zone: &str, part: &SquashPart, answer: &SquashPartAnswer) -> Report {
    match answer {
        SquashPartAnswer::Squashed(squashed) => {
            let mut report = squash_report(zone, squashed);
            if let SquashAnswer::Made(squash) | SquashAnswer::Same(squash) = squashed {
                report.lines.push(part_line(part, &squash.change_id.to_string()));
            }
            report.fields.push(("zone_move".to_string(), OutValue::Null));
            report
        }
        SquashPartAnswer::Reordered { squash, zone_old, zone_new } => {
            let mut report = squash_report(zone, &SquashAnswer::Made(squash.clone()));
            report.lines.push(part_line(part, &squash.change_id.to_string()));
            let now = match part {
                SquashPart::Fix { .. } => "the fix now sits on the squash's source",
                SquashPart::Without { .. } => "the held work now sits above the squash's source",
            };
            report.lines.push(format!("zone/{zone} moved from {zone_old} to {zone_new}: {now}"));
            let zone_move = vec![
                ("old".to_string(), OutValue::Text(zone_old.to_string())),
                ("new".to_string(), OutValue::Text(zone_new.to_string())),
            ];
            report.fields.push(("zone_move".to_string(), OutValue::Object(zone_move)));
            report
        }
        _ => squash_part_refusal_report(zone, part, answer),
    }
}

/// What the part did to the squash: the fix's request folded into its change, or the requests held back.
fn part_line(part: &SquashPart, change_id: &str) -> String {
    match part {
        SquashPart::Fix { request } => format!("folded {request} into {change_id}"),
        SquashPart::Without { requests } => format!("held back {}", requests.join(", ")),
    }
}
