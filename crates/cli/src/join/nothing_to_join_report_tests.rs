// codechi:test zut

use wuji_types::{Oid, Partner, RequestBase};

use super::nothing_to_join_report::nothing_to_join_report;
use verbs::report::{ExitCode, OutValue, Report};

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).expect("a valid oid")
}

fn refusal(lines: &[&str], commit: &str, partners: &[&str]) -> Report {
    Report {
        verb: "join".to_string(),
        exit: ExitCode::Refused,
        outcome: "nothing-to-join".to_string(),
        lines: lines.iter().map(ToString::to_string).collect(),
        owner: Some("core/fix-1".to_string()),
        next: "check that the folder's own work is saved (ccwuji status), then ccwuji join".to_string(),
        fields: vec![(
            "base".to_string(),
            OutValue::Object(vec![
                ("commit".to_string(), OutValue::Text(commit.to_string())),
                ("partners".to_string(), OutValue::Raw(partners.iter().map(ToString::to_string).collect())),
            ]),
        )],
    }
}

#[test]
fn nothing_to_join_report_cases() {
    let cases: Vec<(&str, RequestBase, Option<&str>, Report)> = vec![
        (
            "two partners, one a request",
            RequestBase {
                base: oid("4444444444444444444444444444444444444444"),
                partners: vec![
                    Partner {
                        zone: "web".to_string(),
                        request: None,
                        tip: oid("5555555555555555555555555555555555555555"),
                    },
                    Partner {
                        zone: "api".to_string(),
                        request: Some("r2".to_string()),
                        tip: oid("6666666666666666666666666666666666666666"),
                    },
                ],
            },
            None,
            refusal(
                &[
                    "core/fix-1 changes nothing beyond its partners web, api/r2",
                    "nothing was joined; its commits and snapshots are kept",
                ],
                "4444444444444444444444444444444444444444",
                &[
                    r#"{"zone":"web","tip":"5555555555555555555555555555555555555555"}"#,
                    r#"{"zone":"api","request":"r2","tip":"6666666666666666666666666666666666666666"}"#,
                ],
            ),
        ),
        (
            "no partners, a save moved the branch first",
            RequestBase { base: oid("0123456789abcdef0123456789abcdef01234567"), partners: Vec::new() },
            Some("refs/heads/req/core/fix-1 moved as the work was saved first"),
            refusal(
                &[
                    "refs/heads/req/core/fix-1 moved as the work was saved first",
                    "core/fix-1 changes nothing beyond zone core at 0123456789ab",
                    "nothing was joined; its commits and snapshots are kept",
                ],
                "0123456789abcdef0123456789abcdef01234567",
                &[],
            ),
        ),
    ];
    for (name, base, moved, expected) in cases {
        assert_eq!(nothing_to_join_report("core", "fix-1", &base, moved), expected, "case {name}");
    }
}
