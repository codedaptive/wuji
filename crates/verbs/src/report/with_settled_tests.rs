// codechi:test zit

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
    let gone = Report {
        outcome: "folder-gone".into(),
        lines: vec!["rebased: x".into(), "no folder at /f; nothing else changed".into()],
        ..report()
    };
    let rows: &[(Report, &[&str], &str, &[&str])] = &[
        (report(), &[], "origin", &["squashed zone core"]),
        (report(), &["check.receipt"], "origin", &["squashed zone core", "settled 1 receipt paths to origin"]),
        (report(), &["b/y.json", "a.receipt"], "integration", &["squashed zone core", "settled 2 receipt paths to integration"]),
        (gone, &["a", "b"], "zone", &["rebased: x", "settled 2 receipt paths to zone", "no folder at /f; nothing else changed"]),
    ];
    for (input, settled, onto, lines) in rows {
        let paths: Vec<PathBuf> = settled.iter().map(PathBuf::from).collect();
        let got = with_settled(input.clone(), &paths, onto);
        let expected = Report {
            lines: lines.iter().map(ToString::to_string).collect(),
            fields: vec![
                ("zone".to_string(), OutValue::Text("core".to_string())),
                ("settled".to_string(), OutValue::Texts(settled.iter().map(ToString::to_string).collect())),
            ],
            ..input.clone()
        };
        assert_eq!(got, expected, "settled {settled:?} onto {onto}");
    }
}
