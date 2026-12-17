// codechi:test rit
//! resolution_refusal_report: NotConflicted and OutsideConflicts (one path and two), each with its exit, outcome,
//! lines, owner, next and fields.

use std::path::PathBuf;

use gitio::Oid;
use oplog::ChangeId;

use super::resolution_refusal_report;
use crate::report::{ExitCode, OutValue, Report};

const COMMIT: &str = "1111111111111111111111111111111111111111";
const SOURCE: &str = "2222222222222222222222222222222222222222";
const RESOLUTION: &str = "4444444444444444444444444444444444444444";
const CHANGE: &str = "kkkkllllmmmmnnnnooooppppqqqqrrrr";

const OUTSIDE_NEXT: &str = "make the resolution from the landing merge, changing only its conflicted files, then \
                            ccwuji land 1111111111111111111111111111111111111111 --resolution <commit> --actor <name>";

fn text(name: &str, value: &str) -> (String, OutValue) {
    (name.to_string(), OutValue::Text(value.to_string()))
}

fn refused(outcome: &str, line: &str, owner: Option<&str>, next: &str, paths: Option<&[&str]>) -> Report {
    let mut fields = vec![text("change_id", CHANGE), text("commit", COMMIT), text("resolution", RESOLUTION)];
    if let Some(paths) = paths {
        fields.push(("paths".to_string(), OutValue::Texts(paths.iter().map(ToString::to_string).collect())));
    }
    Report {
        verb: "land".to_string(),
        exit: ExitCode::Refused,
        outcome: outcome.to_string(),
        lines: vec![line.to_string()],
        owner: owner.map(ToString::to_string),
        next: next.to_string(),
        fields,
    }
}

#[test]
fn resolution_refusal_report_answers_not_conflicted_and_outside_conflicts() {
    let squash = ::land::Squash {
        commit: Oid::parse(COMMIT).unwrap(),
        change_id: ChangeId::parse(CHANGE).unwrap(),
        source: Oid::parse(SOURCE).unwrap(),
        requests: vec!["REQ-1".to_string()],
    };
    let one = [PathBuf::from("extra.txt")];
    let two = [PathBuf::from("extra.txt"), PathBuf::from("src/lib.rs")];
    let rows: Vec<(Option<&[PathBuf]>, Report)> = vec![
        (
            None,
            refused(
                "not-conflicted",
                "1111111111111111111111111111111111111111 lands without a conflict, so it takes no resolution; \
                 nothing was landed",
                None,
                "ccwuji land 1111111111111111111111111111111111111111 --actor <name>",
                None,
            ),
        ),
        (
            Some(&one),
            refused(
                "outside-conflicts",
                "the resolution 4444444444444444444444444444444444444444 differs from the landing merge outside its \
                 conflicted files, at extra.txt; nothing was landed",
                Some("whoever made the resolution"),
                OUTSIDE_NEXT,
                Some(&["extra.txt"]),
            ),
        ),
        (
            Some(&two),
            refused(
                "outside-conflicts",
                "the resolution 4444444444444444444444444444444444444444 differs from the landing merge outside its \
                 conflicted files, at extra.txt, src/lib.rs; nothing was landed",
                Some("whoever made the resolution"),
                OUTSIDE_NEXT,
                Some(&["extra.txt", "src/lib.rs"]),
            ),
        ),
    ];
    let resolution = Oid::parse(RESOLUTION).unwrap();
    for (outside, expected) in rows {
        assert_eq!(resolution_refusal_report(&squash, &resolution, outside), expected, "{outside:?}");
    }
}
