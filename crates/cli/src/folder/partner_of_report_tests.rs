//! partner_of_report: each holder named in a line, in the owner and in partner_of, its next by presence, the moved
//! line first and "nothing else changed" last when a snapshot moved.

use std::path::PathBuf;

use super::partner_of_report;
use crate::report::{ExitCode, OutValue, Report};

#[test]
fn partner_of_report_names_each_holder_and_its_step() {
    let holders = [(PathBuf::from("/w/a"), true), (PathBuf::from("/w/b"), false)];
    let next = "ccwuji folder release /w/a --actor <name> or ccwuji folder remove /w/a --drop --actor <name>; \
                ccwuji folder remove /w/b --drop --actor <name>; then repeat this drop";
    let moved = "the snapshot ref moved as the work was saved first";
    let rows: [(Option<&str>, &[&str]); 2] = [
        (None, &["web/other is a partner of /w/a", "web/other is a partner of /w/b", "nothing changed"]),
        (
            Some(moved),
            &[moved, "web/other is a partner of /w/a", "web/other is a partner of /w/b", "nothing else changed"],
        ),
    ];
    for (moved, lines) in rows {
        let expected = Report {
            verb: "folder".to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: lines.iter().map(ToString::to_string).collect(),
            owner: Some("the folders holding web/other as a partner: /w/a, /w/b".to_string()),
            next: next.to_string(),
            fields: vec![("partner_of".to_string(), OutValue::Texts(vec!["/w/a".to_string(), "/w/b".to_string()]))],
        };
        assert_eq!(partner_of_report("web", "other", &holders, moved), expected, "{moved:?}");
    }
}
