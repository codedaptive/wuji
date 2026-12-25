// codechi:test rit
//! zone_status_report: a zone folder's status with and without a paused replay (SPEC-cli 02).
//! Unit tests: zone_status_report is pure.

use std::path::PathBuf;

use wuji_types::Oid;

use super::zone_status_report;
use verbs::report::{ExitCode, OutValue};
use verbs::zone_pause::PausedZone;

const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const C: &str = "cccccccccccccccccccccccccccccccccccccccc";

/// A row: its name, the pause given, then the outcome, lines, `paused` member and next expected.
type Row<'a> = (&'static str, Option<&'a PausedZone>, &'static str, Vec<String>, OutValue, &'static str);

#[test]
fn zone_status_report_shows_the_paused_replay_or_says_there_is_none() {
    let paused = PausedZone {
        folder: PathBuf::from("/w/zone-b"),
        commit: Oid::parse(B).expect("an id"),
        origin: Oid::parse(C).expect("an id"),
        files: vec![PathBuf::from("src/file"), PathBuf::from("docs/a.md")],
        resolved: Vec::new(),
        files_written: false,
    };
    let rows: Vec<Row> = vec![
        (
            "paused",
            Some(&paused),
            "paused",
            vec![
                format!("paused replay of zone b: {B} conflicted replaying onto origin {C}"),
                "  src/file".to_string(),
                "  docs/a.md".to_string(),
            ],
            OutValue::Object(vec![
                ("commit".to_string(), OutValue::Text(B.to_string())),
                ("onto".to_string(), OutValue::Text(C.to_string())),
                ("files".to_string(), OutValue::Texts(vec!["src/file".to_string(), "docs/a.md".to_string()])),
            ]),
            "ccwuji resolve --actor <name>",
        ),
        (
            "none",
            None,
            "not-paused",
            vec!["zone folder of zone b: no paused replay".to_string()],
            OutValue::Null,
            "nothing to resolve here",
        ),
    ];
    for (name, given, outcome, lines, member, next) in rows {
        let report = zone_status_report("b", given);
        assert_eq!(report.verb, "status", "{name}");
        assert_eq!(report.exit, ExitCode::Done, "{name}");
        assert_eq!(report.outcome, outcome, "{name}");
        assert_eq!(report.lines, lines, "{name}");
        assert_eq!(report.owner, None, "{name}");
        assert_eq!(report.next, next, "{name}");
        assert_eq!(
            report.fields,
            vec![("zone".to_string(), OutValue::Text("b".to_string())), ("paused".to_string(), member)],
            "{name}"
        );
    }
}
