// codechi:test rit
//! with_resolution: a recorded resolution adds its line after the landed line and its text field; none adds a Null
//! field and no line.

use wuji_types::Oid;

use super::with_resolution;
use crate::report::{ExitCode, OutValue, Report};

const RESOLUTION: &str = "4444444444444444444444444444444444444444";

fn landed(lines: &[&str], resolution: Option<OutValue>) -> Report {
    let mut fields = vec![("integration".to_string(), OutValue::Text("tip".to_string()))];
    fields.extend(resolution.map(|value| ("resolution".to_string(), value)));
    Report {
        verb: "land".to_string(),
        exit: ExitCode::Done,
        outcome: "landed".to_string(),
        lines: lines.iter().map(ToString::to_string).collect(),
        owner: None,
        next: "publish".to_string(),
        fields,
    }
}

#[test]
fn with_resolution_adds_the_recorded_resolution_or_null() {
    let resolution = Oid::parse(RESOLUTION).unwrap();
    let resolved = "landed on the resolution 4444444444444444444444444444444444444444";
    let rows = [
        (
            Some(&resolution),
            landed(&["landed", resolved, "moved the folder"], Some(OutValue::Text(RESOLUTION.to_string()))),
        ),
        (None, landed(&["landed", "moved the folder"], Some(OutValue::Null))),
    ];
    for (given, expected) in rows {
        assert_eq!(with_resolution(landed(&["landed", "moved the folder"], None), given), expected, "{given:?}");
    }
}
