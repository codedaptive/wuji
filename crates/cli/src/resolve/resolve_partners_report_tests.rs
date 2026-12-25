// codechi:test zut
use std::path::PathBuf;

use ::join::{LeftPartner, Partner, RequestBase, ResolvedBase};
use wuji_types::Oid;

use super::resolve_partners_report;
use crate::report::{ExitCode, OutValue, Report};

type Field = Option<(&'static str, Vec<&'static str>)>;
type Case = (&'static str, Vec<Partner>, Vec<LeftPartner>, &'static str, Vec<&'static str>, &'static str, Field);

const ONTO_ZONE: &str = "rebased: refs/heads/req/core/task moved from 1111111111111111111111111111111111111111 to \
                         2222222222222222222222222222222222222222, replayed onto the zone; the folder moved with it";
const ONTO_MERGE: &str = "rebased: refs/heads/req/core/task moved from 1111111111111111111111111111111111111111 to \
                          2222222222222222222222222222222222222222, replayed onto a new merge \
                          cccccccccccccccccccccccccccccccccccccccc of the zone with its partners; the folder moved \
                          with it";

fn oid(c: char) -> Oid {
    Oid::parse(&c.to_string().repeat(40)).expect("a valid oid")
}

fn partner(zone: &str, request: Option<&str>, tip: char) -> Partner {
    Partner { zone: zone.to_string(), request: request.map(str::to_string), tip: oid(tip) }
}

fn given() -> Report {
    Report {
        verb: "resolve".to_string(),
        exit: ExitCode::Done,
        outcome: "rebased".to_string(),
        lines: vec![ONTO_ZONE.to_string()],
        owner: None,
        next: "run the unit tests".to_string(),
        fields: vec![("from".to_string(), OutValue::Text("1111111111111111111111111111111111111111".to_string()))],
    }
}

#[test]
fn resolve_partners_report_cases() {
    let web_left = LeftPartner { zone: "web".to_string(), files: vec![PathBuf::from("Cargo.toml")] };
    let cases: Vec<Case> = vec![
        ("no partners, none left", vec![], vec![], ONTO_ZONE, vec![], "run the unit tests", None),
        (
            "one kept zone partner",
            vec![partner("web", None, 'd')],
            vec![],
            ONTO_MERGE,
            vec!["partner web kept: the request stands on the merge cccccccccccccccccccccccccccccccccccccccc with it"],
            "ccwuji join",
            Some(("partners", vec![r#"{"zone":"web","tip":"dddddddddddddddddddddddddddddddddddddddd"}"#])),
        ),
        (
            "a kept request partner, then a zone partner",
            vec![partner("api", Some("task"), 'e'), partner("web", None, 'd')],
            vec![],
            ONTO_MERGE,
            vec![
                "partner api/task kept: the request stands on the merge \
                 cccccccccccccccccccccccccccccccccccccccc with it",
                "partner web kept: the request stands on the merge cccccccccccccccccccccccccccccccccccccccc with it",
            ],
            "ccwuji join",
            Some((
                "partners",
                vec![
                    r#"{"zone":"api","request":"task","tip":"eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee"}"#,
                    r#"{"zone":"web","tip":"dddddddddddddddddddddddddddddddddddddddd"}"#,
                ],
            )),
        ),
        (
            "a left partner",
            vec![],
            vec![web_left],
            ONTO_ZONE,
            vec![
                "the request has left its set's merge: it stands on the zone tip without its partners; its unit \
                 tests run without them, and the set's tests run it with them after ccwuji join",
                "partner web left: Cargo.toml",
            ],
            "ccwuji join",
            Some(("left_partners", vec![r#"{"zone":"web","files":["Cargo.toml"]}"#])),
        ),
    ];
    for (name, partners, left_partners, first, lines, next, field) in cases {
        let resolved = ResolvedBase { base: RequestBase { base: oid('c'), partners }, left_partners };
        let mut expected = given();
        expected.lines = vec![first.to_string()];
        expected.lines.extend(lines.iter().map(|line| line.to_string()));
        expected.next = next.to_string();
        expected.fields.extend(field.map(|(key, objects)| {
            (key.to_string(), OutValue::Raw(objects.iter().map(|object| object.to_string()).collect()))
        }));
        assert_eq!(resolve_partners_report(given(), &resolved), expected, "case {name}");
    }
}
