// codechi:test zit
//! with_zone_settled: the `settled` object of every zone given, a line for each zone that settled any path, the rest
//! unchanged. Unit tests: pure.

use std::path::PathBuf;

use super::with_zone_settled;
use verbs::report::{ExitCode, OutValue, Report};

fn report() -> Report {
    Report {
        verb: "after-publish".to_string(),
        exit: ExitCode::Done,
        outcome: "moved".to_string(),
        lines: vec!["zone core moved".to_string()],
        owner: None,
        next: String::new(),
        fields: vec![("held".to_string(), OutValue::Texts(Vec::new()))],
    }
}

/// Each zone given with its settled paths, the report's expected lines, its expected `settled` field.
type Row<'a> = (&'a [(&'a str, &'a [&'a str])], &'a [&'a str], OutValue);

#[test]
fn with_zone_settled_adds_the_object_and_a_line_per_settling_zone() {
    let rows: &[Row] = &[
        (&[], &["zone core moved"], OutValue::Object(Vec::new())),
        (
            &[("core", &[])],
            &["zone core moved"],
            OutValue::Object(vec![("core".to_string(), OutValue::Texts(Vec::new()))]),
        ),
        (
            &[("core", &["check.receipt"]), ("docs", &[]), ("web", &["b/y.json", "a.receipt"])],
            &[
                "zone core moved",
                "settled 1 receipt paths to origin, then each replayed commit, in zone core",
                "settled 2 receipt paths to origin, then each replayed commit, in zone web",
            ],
            OutValue::Object(vec![
                ("core".to_string(), OutValue::Texts(vec!["check.receipt".to_string()])),
                ("docs".to_string(), OutValue::Texts(Vec::new())),
                ("web".to_string(), OutValue::Texts(vec!["b/y.json".to_string(), "a.receipt".to_string()])),
            ]),
        ),
    ];
    for (zones, lines, settled) in rows {
        let given: Vec<(String, Vec<PathBuf>)> =
            zones.iter().map(|(zone, paths)| (zone.to_string(), paths.iter().map(PathBuf::from).collect())).collect();
        let expected = Report {
            lines: lines.iter().map(ToString::to_string).collect(),
            fields: vec![
                ("held".to_string(), OutValue::Texts(Vec::new())),
                ("settled".to_string(), settled.clone()),
            ],
            ..report()
        };
        assert_eq!(with_zone_settled(report(), &given), expected, "zones {zones:?}");
    }
}
