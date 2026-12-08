//! widen_narrow_report: widen and narrow, each changed and not, with their outcome, lines, next and fields.

use std::path::Path;

use folders::ConeSet;

use super::widen_narrow_report;
use crate::report::{ExitCode, OutValue, Report};

#[test]
fn widen_narrow_report_cases() {
    let widen_next = "ccwuji folder narrow /w/f --actor <name> sets the cone back after the run";
    let rows: Vec<(&str, bool, &str, Vec<&str>, &str)> = vec![
        ("widen", true, "widened", vec!["widened the cone of /w/f to: docs, src"], widen_next),
        (
            "widen",
            false,
            "already-widened",
            vec!["the cone of /w/f already holds those paths", "nothing changed"],
            widen_next,
        ),
        ("narrow", true, "narrowed", vec!["narrowed the cone of /w/f to: docs, src"], "nothing to do"),
        (
            "narrow",
            false,
            "already-narrowed",
            vec!["the cone of /w/f is already what its record asks", "nothing changed"],
            "nothing to do",
        ),
    ];
    let paths = vec!["docs".to_string(), "src".to_string()];
    for (sub, changed, outcome, lines, next) in rows {
        let report = widen_narrow_report(sub, Path::new("/w/f"), &ConeSet { paths: paths.clone(), changed });
        let expected = Report {
            verb: "folder".to_string(),
            exit: ExitCode::Done,
            outcome: outcome.to_string(),
            lines: lines.iter().map(ToString::to_string).collect(),
            owner: None,
            next: next.to_string(),
            fields: vec![
                ("folder".to_string(), OutValue::Text("/w/f".to_string())),
                ("paths".to_string(), OutValue::Texts(paths.clone())),
                ("changed".to_string(), OutValue::Bool(changed)),
            ],
        };
        assert_eq!(report, expected, "{sub} {changed}");
    }
}
