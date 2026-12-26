// codechi:test zit
//! choice_refusal: a completed join of a paused zone is the zone-paused refusal (SPEC-cli 06); of an unpaused zone it
//! stays the ZoneOwns refusal; a choice that moved no zone branch is undo_refusal's answer, paused or not.
//! Unit tests: choice_refusal is pure.

use std::path::Path;

use super::{choice_refusal, UndoChoice};
use verbs::report::{ExitCode, Holder, OutValue, Report};

fn report(outcome: &str, lines: &[&str], owner: Option<&str>, next: &str, fields: Vec<(String, OutValue)>) -> Report {
    Report {
        verb: "undo".to_string(),
        exit: ExitCode::Refused,
        outcome: outcome.to_string(),
        lines: lines.iter().map(ToString::to_string).collect(),
        owner: owner.map(str::to_string),
        next: next.to_string(),
        fields,
    }
}

#[test]
fn choice_refusal_answers_a_zone_op_of_a_paused_zone_with_the_zone_paused_refusal() {
    let zone_owns = UndoChoice::ZoneOwns { op_id: "op-9".to_string() };
    let resolved = UndoChoice::Resolved { op_id: "op-8".to_string() };
    let paused = Some(Path::new("/w/zone-a"));
    let rows: Vec<(&str, UndoChoice, Option<&Path>, Option<Report>)> = vec![
        (
            "zone op, zone paused",
            zone_owns.clone(),
            paused,
            Some(report(
                "zone-paused",
                &[
                    "zone a is paused in /w/zone-a: after-publish left its replay onto origin conflicted",
                    "nothing was undone",
                ],
                Some("the zone's coordinator"),
                "cd /w/zone-a, then ccwuji resolve --actor <name>",
                vec![("paused_folder".to_string(), OutValue::Text("/w/zone-a".to_string()))],
            )),
        ),
        (
            "zone op, zone not paused",
            zone_owns,
            None,
            Some(report(
                "refused",
                &["op op-9 is a completed join: the zone owns it now", "nothing was changed"],
                Some("the zone's coordinator"),
                "ask the zone's coordinator to back out op op-9",
                Vec::new(),
            )),
        ),
        (
            "no zone op, zone paused",
            resolved,
            paused,
            Some(report(
                "refused",
                &[
                    "op op-8 resolved a join before Wuji recorded the paused join, so undo cannot put it back",
                    "nothing was changed",
                ],
                None,
                "change the files, ccwuji save, then ccwuji join",
                Vec::new(),
            )),
        ),
        ("nothing, zone paused", UndoChoice::Nothing, paused, None),
    ];
    for (name, choice, folder, expected) in rows {
        assert_eq!(choice_refusal(&choice, "a", folder, Holder::Request), expected, "{name}");
    }
}
