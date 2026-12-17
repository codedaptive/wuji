// codechi:test rit
use std::path::PathBuf;

use gitio::Oid;
use land::{Squash, SquashAnswer, SquashRequestAnswer};
use oplog::ChangeId;

use super::squash_request_report;
use crate::report::{ExitCode, OutValue, Report};

const COMMIT: &str = "1111111111111111111111111111111111111111";
const SOURCE: &str = "2222222222222222222222222222222222222222";
const CHANGE: &str = "kkkkllllmmmmnnnnooooppppqqqqrrrr";
const REVIEW: &str = "ccwuji would-merge 1111111111111111111111111111111111111111 --actor <name>, then hand change \
                      kkkkllllmmmmnnnnooooppppqqqqrrrr (commit 1111111111111111111111111111111111111111) to review";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn squash() -> Squash {
    Squash {
        commit: oid(COMMIT),
        change_id: ChangeId::parse(CHANGE).unwrap(),
        source: oid(SOURCE),
        requests: vec!["task".to_string()],
    }
}

fn text(name: &str, value: &str) -> (String, OutValue) {
    (name.to_string(), OutValue::Text(value.to_string()))
}

fn squashed_fields() -> Vec<(String, OutValue)> {
    vec![
        text("zone", "core"),
        text("change_id", CHANGE),
        text("commit", COMMIT),
        text("source", SOURCE),
        ("requests".to_string(), OutValue::Texts(vec!["task".to_string()])),
        text("request", "task"),
        text("ref", "refs/wuji/request-squash/core/task"),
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
fn each_squash_request_answer_is_its_report() {
    let alone = "squashed core/task alone at refs/wuji/request-squash/core/task";
    let rows = [
        (
            "Made",
            SquashRequestAnswer::Squashed(SquashAnswer::Made(squash())),
            Report {
                fields: squashed_fields(),
                ..report(
                    ExitCode::Done,
                    "squashed",
                    &[
                        alone,
                        "squashed zone core as change kkkkllllmmmmnnnnooooppppqqqqrrrr: commit \
                         1111111111111111111111111111111111111111",
                        "it squashes core/task at commit 2222222222222222222222222222222222222222",
                        "requests: task",
                    ],
                    None,
                    REVIEW,
                )
            },
        ),
        (
            "Same",
            SquashRequestAnswer::Squashed(SquashAnswer::Same(squash())),
            Report {
                fields: squashed_fields(),
                ..report(
                    ExitCode::Done,
                    "already-squashed",
                    &[
                        alone,
                        "zone core's squash is already commit 1111111111111111111111111111111111111111 (change \
                         kkkkllllmmmmnnnnooooppppqqqqrrrr); nothing was written",
                        "requests: task",
                    ],
                    None,
                    REVIEW,
                )
            },
        ),
        (
            "Nothing",
            SquashRequestAnswer::Squashed(SquashAnswer::Nothing { source: oid(SOURCE) }),
            Report {
                fields: vec![text("zone", "core"), text("source", SOURCE)],
                ..report(
                    ExitCode::Done,
                    "nothing-to-squash",
                    &["zone core at 2222222222222222222222222222222222222222 holds nothing origin lacks; nothing was \
                       written"],
                    None,
                    "nothing to do",
                )
            },
        ),
        (
            "ReplayConflicted",
            SquashRequestAnswer::ReplayConflicted {
                commit: oid(COMMIT),
                files: vec![PathBuf::from("src/a"), PathBuf::from("src/b")],
            },
            Report {
                fields: vec![
                    text("zone", "core"),
                    text("request", "task"),
                    text("commit", COMMIT),
                    ("files".to_string(), OutValue::Texts(vec!["src/a".to_string(), "src/b".to_string()])),
                ],
                ..report(
                    ExitCode::Conflict,
                    "conflict",
                    &[
                        "commit 1111111111111111111111111111111111111111 of core/task does not apply to origin \
                         without the zone's other work",
                        "src/a",
                        "src/b",
                        "nothing was written and no ref moved",
                    ],
                    Some("zone core"),
                    "ccwuji squash core --actor <name>",
                )
            },
        ),
        (
            "MergeInRequest",
            SquashRequestAnswer::MergeInRequest { commit: oid(COMMIT) },
            report(
                ExitCode::Refused,
                "refused",
                &[
                    "commit 1111111111111111111111111111111111111111 of core/task is a merge, so it cannot be squashed \
                     alone",
                    "nothing moved",
                ],
                Some("the request's history"),
                "ccwuji squash core --actor <name>",
            ),
        ),
        (
            "Landing",
            SquashRequestAnswer::Landing { commit: oid(COMMIT), change_id: ChangeId::parse(CHANGE).unwrap() },
            report(
                ExitCode::Refused,
                "refused",
                &[
                    "squash 1111111111111111111111111111111111111111 of core/task is the landing in flight (change \
                     kkkkllllmmmmnnnnooooppppqqqqrrrr), so it cannot be squashed again",
                    "nothing was moved",
                ],
                Some("the landing in flight"),
                "ccwuji publish --actor <name> or ccwuji back-out --actor <name>, then repeat the same command",
            ),
        ),
    ];
    for (name, answer, expected) in rows {
        assert_eq!(squash_request_report("core", "task", &answer), expected, "{name}");
    }
}
