//! on_merge_refusal: no merge is let through; a merge is refused exit 3 naming the merge and its partner zones, with
//! the plain refresh as the next step.

use std::path::Path;

use folders::{RecordedBase, RequestPartner};
use gitio::Oid;

use super::on_merge_refusal;
use crate::report::{ExitCode, OutValue, Report};

const MERGE: &str = "1111111111111111111111111111111111111111";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

#[test]
fn on_merge_refusal_cases() {
    let partner = |zone: &str, tip: &str| RequestPartner { zone: zone.to_string(), request: None, tip: oid(tip) };
    let one = RecordedBase { base: oid(MERGE), partners: vec![partner("web", "2222222222222222222222222222222222222222")] };
    let two = RecordedBase {
        base: oid(MERGE),
        partners: vec![
            partner("web", "2222222222222222222222222222222222222222"),
            partner("docs", "3333333333333333333333333333333333333333"),
        ],
    };
    let refused = |zones: &str| Report {
        verb: "commit-files".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![
            format!(
                "the zone folder /w/core stands on the partner merge 1111111111111111111111111111111111111111 with \
                 zones {zones}: a commit there would carry partner content onto zone/core"
            ),
            "nothing was written and no ref moved".to_string(),
        ],
        owner: Some("zone core".to_string()),
        next: "ccwuji folder refresh /w/core --actor <name>, then ccwuji commit-files again".to_string(),
        fields: vec![
            ("zone".to_string(), OutValue::Text("core".to_string())),
            ("merge".to_string(), OutValue::Text(MERGE.to_string())),
        ],
    };
    let rows: Vec<(&str, Option<&RecordedBase>, Option<Report>)> = vec![
        ("no merge", None, None),
        ("one partner", Some(&one), Some(refused("web"))),
        ("two partners in order", Some(&two), Some(refused("web, docs"))),
    ];
    for (name, merge, expected) in rows {
        assert_eq!(on_merge_refusal("core", Path::new("/w/core"), merge), expected, "row {name}");
    }
}
