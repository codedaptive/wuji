// codechi:test rit
//! paused_field: one {zone, folder, commit} object per zone found paused or paused by this run, in order; the other
//! outcomes left out. Unit tests: pure.

use std::path::PathBuf;

use wuji_types::Oid;

use super::{paused_field, ZonePauseOutcome};
use verbs::report::OutValue;

const COMMIT: &str = "3a7d1c9e5b2f8a4d6c0e9b1f7a3d5c8e2b4f6a90";
const OTHER: &str = "9c1f3e2a7b6d5c4e3f2a1b0c9d8e7f6a5b4c3d2e";

fn entry(zone: &str, folder: &str, commit: &str) -> OutValue {
    OutValue::Object(vec![
        ("zone".to_string(), OutValue::Text(zone.to_string())),
        ("folder".to_string(), OutValue::Text(folder.to_string())),
        ("commit".to_string(), OutValue::Text(commit.to_string())),
    ])
}

/// A case's name, the pauses given, the field expected.
type Row = (&'static str, Vec<(String, ZonePauseOutcome)>, OutValue);

#[test]
fn paused_field_lists_found_and_paused_zones() {
    let oid = |hex: &str| Oid::parse(hex).unwrap();
    let rows: Vec<Row> = vec![
        ("none", Vec::new(), OutValue::List(Vec::new())),
        (
            "found then paused, the rest left out",
            vec![
                ("cli".to_string(), ZonePauseOutcome::Found { folder: PathBuf::from("/z/cli"), commit: oid(OTHER) }),
                ("join".to_string(), ZonePauseOutcome::NoFolder),
                ("land".to_string(), ZonePauseOutcome::Paused { folder: PathBuf::from("/z/land"), commit: oid(COMMIT) }),
                ("gitio".to_string(), ZonePauseOutcome::NotAtTip { folder: PathBuf::from("/z/gitio") }),
                ("oplog".to_string(), ZonePauseOutcome::NotPaused { why: "read-only".to_string() }),
            ],
            OutValue::List(vec![entry("cli", "/z/cli", OTHER), entry("land", "/z/land", COMMIT)]),
        ),
    ];
    for (case, pauses, expected) in rows {
        assert_eq!(paused_field(&pauses), expected, "{case}");
    }
}
