// codechi:test rit
//! merge_refresh_report: the back-from line and outcome, the partners line and the merge's fields with the zone's tip,
//! and the partners already in the zone, each added after the report's first line in that order.

use folders::{RecordedBase, RequestPartner};
use wuji_types::Oid;

use super::merge_refresh_report;
use crate::report::{ExitCode, OutValue, Report};

const TIP: &str = "1111111111111111111111111111111111111111";
const MERGE: &str = "2222222222222222222222222222222222222222";
const WEB: &str = "3333333333333333333333333333333333333333";
const BACK: &str = "brought back from the partner merge 2222222222222222222222222222222222222222 and removed it from \
                    the folder's record";
const PARTNERS: &str = "partners: web at 3333333333333333333333333333333333333333";
const IN_ZONE: &str = "already in zone core, not merged as partners: docs";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn text(value: &str) -> OutValue {
    OutValue::Text(value.to_string())
}

/// refresh_report's shape: a first line, a move line; the fields folder and tip (`tip`).
fn report(outcome: &str, lines: &[&str], tip: &str, more: Vec<(&str, OutValue)>) -> Report {
    Report {
        verb: "folder".to_string(),
        exit: ExitCode::Done,
        outcome: outcome.to_string(),
        lines: lines.iter().map(ToString::to_string).collect(),
        owner: None,
        next: "nothing to do".to_string(),
        fields: [("folder", text("/w/zone-core")), ("tip", text(tip))]
            .into_iter()
            .chain(more)
            .map(|(name, value)| (name.to_string(), value))
            .collect(),
    }
}

/// A row: its name, the report given, onto, in_zone, back_from, the report expected.
type Row<'a> = (&'a str, Report, Option<&'a RecordedBase>, &'a [String], Option<Oid>, Report);

#[test]
fn merge_refresh_report_cases() {
    let merge = RecordedBase {
        base: oid(MERGE),
        partners: vec![RequestPartner { zone: "web".to_string(), request: None, tip: oid(WEB) }],
    };
    let merged = format!("{{\"zone\":\"web\",\"tip\":\"{WEB}\"}}");
    let in_zone = vec!["docs".to_string()];
    let docs = || ("partners_in_zone", OutValue::Texts(vec!["docs".to_string()]));
    let rows: Vec<Row> = vec![
        (
            "nothing to add",
            report("already-refreshed", &["first", "moved"], TIP, vec![]),
            None,
            &[],
            None,
            report("already-refreshed", &["first", "moved"], TIP, vec![]),
        ),
        (
            "brought back",
            report("already-refreshed", &["first", "moved"], TIP, vec![]),
            None,
            &[],
            Some(oid(MERGE)),
            report("refreshed", &["first", BACK, "moved"], TIP, vec![]),
        ),
        (
            "onto a merge, a partner already in the zone",
            report("refreshed", &["first", "moved"], MERGE, vec![]),
            Some(&merge),
            &in_zone,
            None,
            report(
                "refreshed",
                &["first", PARTNERS, IN_ZONE, "moved"],
                TIP,
                vec![("merge", text(MERGE)), ("partners", OutValue::Raw(vec![merged.clone()])), docs()],
            ),
        ),
        (
            "every partner already in the zone",
            report("already-refreshed", &["first", "moved"], TIP, vec![]),
            None,
            &in_zone,
            None,
            report("already-refreshed", &["first", IN_ZONE, "moved"], TIP, vec![docs()]),
        ),
    ];
    for (name, given, onto, in_zone, back_from, expected) in rows {
        let actual = merge_refresh_report(given, "core", &oid(TIP), onto, in_zone, back_from.as_ref());
        assert_eq!(actual, expected, "row {name}");
    }
}
