// codechi:test zut
use std::path::PathBuf;

use wuji_types::LeftPartner;

use super::left_set_report;
use verbs::report::{ExitCode, OutValue, Report};

const LEFT: &str = "the request has left its set's merge: it stands on the zone tip without its partners; its unit \
                    tests run without them, and the set's tests run it with them after ccwuji join";

type Case = (&'static str, Vec<LeftPartner>, Vec<&'static str>, Vec<&'static str>);

fn report(lines: &[&str], next: &str, fields: Vec<(String, OutValue)>) -> Report {
    Report {
        verb: "resolve".to_string(),
        exit: ExitCode::Done,
        outcome: "rebased".to_string(),
        lines: lines.iter().map(|line| line.to_string()).collect(),
        owner: None,
        next: next.to_string(),
        fields,
    }
}

fn left(zone: &str, files: &[&str]) -> LeftPartner {
    LeftPartner { zone: zone.to_string(), files: files.iter().map(PathBuf::from).collect() }
}

#[test]
fn left_set_report_cases() {
    let cases: Vec<Case> = vec![
        (
            "one partner, one file",
            vec![left("web", &["Cargo.toml"])],
            vec!["rebased: the request moved", LEFT, "partner web left: Cargo.toml"],
            vec![r#"{"zone":"web","files":["Cargo.toml"]}"#],
        ),
        (
            "two partners in order, two files each",
            vec![left("web", &["Cargo.toml", "web/a.txt"]), left("api", &["Cargo.lock", "api/b.txt"])],
            vec![
                "rebased: the request moved",
                LEFT,
                "partner web left: Cargo.toml, web/a.txt",
                "partner api left: Cargo.lock, api/b.txt",
            ],
            vec![
                r#"{"zone":"web","files":["Cargo.toml","web/a.txt"]}"#,
                r#"{"zone":"api","files":["Cargo.lock","api/b.txt"]}"#,
            ],
        ),
    ];
    for (name, partners, lines, objects) in cases {
        let from = ("from".to_string(), OutValue::Text("1111111111111111111111111111111111111111".to_string()));
        let objects = OutValue::Raw(objects.iter().map(|object| object.to_string()).collect());
        let given = report(&["rebased: the request moved"], "run the unit tests", vec![from.clone()]);
        let expected = report(&lines, "ccwuji join", vec![from, ("left_partners".to_string(), objects)]);
        assert_eq!(left_set_report(given, &partners), expected, "case {name}");
    }
}
