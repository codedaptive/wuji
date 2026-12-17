// codechi:test zit
//! report_field: the first field with the name, or None.

use super::report_field;
use crate::report::{ExitCode, OutValue, Report};

#[test]
fn field_by_name() {
    let report = Report {
        verb: "join".to_string(),
        exit: ExitCode::Conflict,
        outcome: "conflicted".to_string(),
        lines: Vec::new(),
        owner: None,
        next: "ccwuji resolve".to_string(),
        fields: vec![
            ("files".to_string(), OutValue::Texts(vec!["a".to_string()])),
            ("count".to_string(), OutValue::Number(2)),
            ("count".to_string(), OutValue::Number(3)),
        ],
    };
    let rows: [(&str, Option<OutValue>); 4] = [
        ("files", Some(OutValue::Texts(vec!["a".to_string()]))),
        ("count", Some(OutValue::Number(2))),
        ("pairs", None),
        ("", None),
    ];
    for (name, expected) in rows {
        assert_eq!(report_field(&report, name), expected.as_ref(), "{name:?}");
    }
}
