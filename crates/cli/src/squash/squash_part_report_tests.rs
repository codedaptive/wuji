// codechi:test rit
//! squash_part_report: Squashed (each squash answer) and Reordered, for --fix and --without, each with its exit,
//! outcome, lines, next and fields; a refusal goes to squash_part_refusal_report.

use std::path::PathBuf;

use gitio::Oid;
use land::{Squash, SquashAnswer, SquashPart, SquashPartAnswer};
use oplog::ChangeId;

use super::squash_part_report;
use crate::report::{ExitCode, OutValue, Report};

const COMMIT: &str = "1111111111111111111111111111111111111111";
const SOURCE: &str = "2222222222222222222222222222222222222222";
const OLD: &str = "3333333333333333333333333333333333333333";
const NEW: &str = "4444444444444444444444444444444444444444";
const CHANGE: &str = "kkkkllllmmmmnnnnooooppppqqqqrrrr";
const REVIEW: &str = "ccwuji would-merge 1111111111111111111111111111111111111111 --actor <name>, then hand change \
                      kkkkllllmmmmnnnnooooppppqqqqrrrr (commit 1111111111111111111111111111111111111111) to review";

fn oid(text: &str) -> Oid {
    Oid::parse(text).unwrap()
}

fn squash() -> Squash {
    Squash {
        commit: oid(COMMIT),
        change_id: ChangeId::parse(CHANGE).unwrap(),
        source: oid(SOURCE),
        requests: vec!["r1".to_string(), "r3".to_string()],
    }
}

fn text(name: &str, value: &str) -> (String, OutValue) {
    (name.to_string(), OutValue::Text(value.to_string()))
}

fn squash_fields(zone_move: OutValue) -> Vec<(String, OutValue)> {
    vec![
        text("zone", "a"),
        text("change_id", CHANGE),
        text("commit", COMMIT),
        text("source", SOURCE),
        ("requests".to_string(), OutValue::Texts(vec!["r1".to_string(), "r3".to_string()])),
        ("zone_move".to_string(), zone_move),
    ]
}

fn report(exit: ExitCode, outcome: &str, lines: &[&str], owner: Option<&str>, next: &str) -> Report {
    Report {
        verb: "squash".to_string(),
        exit,
        outcome: outcome.to_string(),
        lines: lines.iter().map(|line| line.to_string()).collect(),
        owner: owner.map(str::to_string),
        next: next.to_string(),
        fields: Vec::new(),
    }
}

#[test]
fn squash_part_report_reports_each_answer_for_each_part() {
    let fix = SquashPart::Fix { request: "r3".to_string() };
    let without = SquashPart::Without { requests: vec!["r2".to_string(), "r4".to_string()] };
    let moved = OutValue::Object(vec![text("old", OLD), text("new", NEW)]);
    let reordered = SquashPartAnswer::Reordered { squash: squash(), zone_old: oid(OLD), zone_new: oid(NEW) };
    let made_lines = [
        "squashed zone a as change kkkkllllmmmmnnnnooooppppqqqqrrrr: commit 1111111111111111111111111111111111111111",
        "it squashes zone tip 2222222222222222222222222222222222222222",
        "requests: r1, r3",
    ];
    let same_first = "zone a's squash is already commit 1111111111111111111111111111111111111111 (change \
                      kkkkllllmmmmnnnnooooppppqqqqrrrr); nothing was written";
    let folded = "folded r3 into kkkkllllmmmmnnnnooooppppqqqqrrrr";
    let fix_moved = "zone/a moved from 3333333333333333333333333333333333333333 to \
                     4444444444444444444444444444444444444444: the fix now sits on the squash's source";
    let held_moved = "zone/a moved from 3333333333333333333333333333333333333333 to \
                      4444444444444444444444444444444444444444: the held work now sits above the squash's source";
    let conflict_next = "bring zone a up to date with origin through a request (ccwuji folder request a <request> \
                         <path> --paths <path>... --actor <name>), then ccwuji squash a --actor <name>";

    for (name, part, answer, expected) in [
        ("fix made", &fix, SquashPartAnswer::Squashed(SquashAnswer::Made(squash())), Report {
            fields: squash_fields(OutValue::Null),
            ..report(ExitCode::Done, "squashed", &[made_lines[0], made_lines[1], made_lines[2], folded], None, REVIEW)
        }),
        ("without same", &without, SquashPartAnswer::Squashed(SquashAnswer::Same(squash())), Report {
            fields: squash_fields(OutValue::Null),
            ..report(ExitCode::Done, "already-squashed", &[same_first, "requests: r1, r3", "held back r2, r4"], None,
                REVIEW)
        }),
        ("fix nothing", &fix, SquashPartAnswer::Squashed(SquashAnswer::Nothing { source: oid(SOURCE) }), Report {
            fields: vec![text("zone", "a"), text("source", SOURCE), ("zone_move".to_string(), OutValue::Null)],
            ..report(ExitCode::Done, "nothing-to-squash",
                &["zone a at 2222222222222222222222222222222222222222 holds nothing origin lacks; nothing was written"],
                None, "nothing to do")
        }),
        ("without conflicted", &without,
            SquashPartAnswer::Squashed(SquashAnswer::Conflicted { files: vec![PathBuf::from("src/a/x")] }), Report {
            fields: vec![
                text("zone", "a"),
                ("files".to_string(), OutValue::Texts(vec!["src/a/x".to_string()])),
                ("zone_move".to_string(), OutValue::Null),
            ],
            ..report(ExitCode::Conflict, "conflict",
                &["zone a conflicts with origin in:", "src/a/x", "nothing was written and no ref moved"],
                Some("zone a"), conflict_next)
        }),
        ("fix reordered", &fix, reordered.clone(), Report {
            fields: squash_fields(moved.clone()),
            ..report(ExitCode::Done, "squashed", &[made_lines[0], made_lines[1], made_lines[2], folded, fix_moved],
                None, REVIEW)
        }),
        ("without reordered", &without, reordered, Report {
            fields: squash_fields(moved),
            ..report(ExitCode::Done, "squashed",
                &[made_lines[0], made_lines[1], made_lines[2], "held back r2, r4", held_moved], None, REVIEW)
        }),
        ("refusal", &without, SquashPartAnswer::MergeInZone { commit: oid(OLD) }, report(ExitCode::Refused, "refused",
            &["zone a holds merge commit 3333333333333333333333333333333333333333, which cannot be moved as one \
               change", "nothing was moved"], Some("the zone branch"), "ccwuji squash a --actor <name>")),
    ] {
        assert_eq!(squash_part_report("a", part, &answer), expected, "{name}");
    }
}
