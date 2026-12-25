// codechi:test rit
//! release_report: not on partners, released and conflicted, with and without what the save moved first.

use std::path::PathBuf;

use join::{ReleaseAnswer, RequestBase};
use wuji_types::Oid;

use super::release_report;
use crate::report::{ExitCode, OutValue, Report};

fn oid(digit: &str) -> Oid {
    Oid::parse(&digit.repeat(40)).expect("a valid oid")
}

fn text(value: &str) -> OutValue {
    OutValue::Text(value.to_string())
}

fn report(exit: ExitCode, outcome: &str, lines: &[&str], next: &str, fields: Vec<(String, OutValue)>) -> Report {
    Report {
        verb: "folder".to_string(),
        exit,
        outcome: outcome.to_string(),
        lines: lines.iter().map(ToString::to_string).collect(),
        owner: (exit != ExitCode::Done).then(|| "the set that holds request task".to_string()),
        next: next.to_string(),
        fields,
    }
}

#[test]
fn release_report_cases() {
    let (a, b, c) = (oid("a"), oid("b"), oid("c"));
    let base = RequestBase { base: c.clone(), partners: vec![] };
    let released = ReleaseAnswer::Released { from: a.clone(), to: b.clone(), base };
    let conflicted = ReleaseAnswer::Conflicted { files: vec![PathBuf::from("web/w.txt"), PathBuf::from("Cargo.toml")] };
    let moved = "refs/heads/req/core/task moved as the work was saved first";
    let rows: Vec<(ReleaseAnswer, Option<&str>, Report)> = vec![
        (
            ReleaseAnswer::NotOnPartners,
            None,
            report(
                ExitCode::Done,
                "not-on-partners",
                &["request task stands on no partners", "nothing changed"],
                "nothing to do",
                vec![],
            ),
        ),
        (
            released,
            None,
            report(
                ExitCode::Done,
                "released",
                &[&format!("released task from its partners onto {c}")],
                "ccwuji join",
                vec![
                    ("from".to_string(), text(a.as_str())),
                    ("to".to_string(), text(b.as_str())),
                    ("base".to_string(), text(c.as_str())),
                    ("files".to_string(), OutValue::Texts(vec![])),
                ],
            ),
        ),
        (
            conflicted,
            Some(moved),
            report(
                ExitCode::Refused,
                "refused",
                &[
                    moved,
                    "replaying task's own commits onto the zone conflicts on these files:",
                    "  web/w.txt",
                    "  Cargo.toml",
                    "the request keeps its partners; its join takes only its own commits onto the zone",
                ],
                "keep the request in its set",
                vec![("files".to_string(), OutValue::Texts(vec!["web/w.txt".to_string(), "Cargo.toml".to_string()]))],
            ),
        ),
    ];
    for (answer, moved, expected) in rows {
        assert_eq!(release_report("task", &answer, moved), expected, "{answer:?}");
    }
}
