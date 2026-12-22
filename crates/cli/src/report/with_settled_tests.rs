// codechi:test zit
//! with_settled: the `settled` field always, the settled line only when a path settled, the rest unchanged. Unit
//! tests: pure.

use std::path::PathBuf;

use super::{with_settled, ExitCode, OutValue, Report};

fn report() -> Report {
    Report {
        verb: "squash".to_string(),
        exit: ExitCode::Done,
        outcome: "squashed".to_string(),
        lines: vec!["squashed zone core".to_string()],
        owner: None,
        next: "ccwuji land".to_string(),
        fields: vec![("zone".to_string(), OutValue::Text("core".to_string()))],
    }
}

#[test]
fn with_settled_adds_the_field_and_the_line() {
    let rows: &[(&[&str], &str, &[&str])] = &[
        (&[], "origin", &["squashed zone core"]),
        (&["check.receipt"], "origin", &["squashed zone core", "settled 1 receipt paths to origin"]),
        (
            &["b/y.json", "a.receipt"],
            "integration",
            &["squashed zone core", "settled 2 receipt paths to integration"],
        ),
    ];
    for (settled, onto, lines) in rows {
        let paths: Vec<PathBuf> = settled.iter().map(PathBuf::from).collect();
        let got = with_settled(report(), &paths, onto);
        let expected = Report {
            lines: lines.iter().map(ToString::to_string).collect(),
            fields: vec![
                ("zone".to_string(), OutValue::Text("core".to_string())),
                ("settled".to_string(), OutValue::Texts(settled.iter().map(ToString::to_string).collect())),
            ],
            ..report()
        };
        assert_eq!(got, expected, "settled {settled:?} onto {onto}");
    }
}
