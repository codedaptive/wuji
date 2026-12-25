// codechi:test rit
//! on_merge_refusal: no merge is let through; a merge is refused exit 3 naming the merge and its partner zones, with
//! the plain refresh as the next step. Each next is compared as a POSIX shell prints it (fill_next_words with
//! shell_word_for for POSIX); the line shows the folder raw.

use std::path::Path;

use wuji_types::{Oid, RecordedBase, RequestPartner};

use super::on_merge_refusal;
use crate::report::shell_word_for;
use verbs::report::{fill_next_words,ExitCode, OutValue, Report};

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
    let refused = |folder: &str, next: &str, zones: &str| Report {
        verb: "commit-files".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![
            format!(
                "the zone folder {folder} stands on the partner merge 1111111111111111111111111111111111111111 with \
                 zones {zones}: a commit there would carry partner content onto zone/core"
            ),
            "nothing was written and no ref moved".to_string(),
        ],
        owner: Some("zone core".to_string()),
        next: next.to_string(),
        fields: vec![
            ("zone".to_string(), OutValue::Text("core".to_string())),
            ("merge".to_string(), OutValue::Text(MERGE.to_string())),
        ],
    };
    let refresh = "ccwuji folder refresh /w/core --actor <name>, then ccwuji commit-files again";
    let rows: Vec<(&str, &str, Option<&RecordedBase>, Option<Report>)> = vec![
        ("no merge", "/w/core", None, None),
        ("one partner", "/w/core", Some(&one), Some(refused("/w/core", refresh, "web"))),
        ("two partners in order", "/w/core", Some(&two), Some(refused("/w/core", refresh, "web, docs"))),
        (
            "a folder with a space",
            "/w/a b",
            Some(&one),
            Some(refused(
                "/w/a b",
                "ccwuji folder refresh '/w/a b' --actor <name>, then ccwuji commit-files again",
                "web",
            )),
        ),
    ];
    for (name, folder, merge, expected) in rows {
        let printed = on_merge_refusal("core", Path::new(folder), merge).map(|mut report| {
            report.next = fill_next_words(&report.next, |word| shell_word_for(word, false));
            report
        });
        assert_eq!(printed, expected, "row {name}");
    }
}
