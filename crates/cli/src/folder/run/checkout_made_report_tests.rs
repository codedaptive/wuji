// codechi:test zut
use std::path::Path;

use verbs::report::{ExitCode, OutValue, Report};
use wuji_types::{CheckoutRecord, Oid};

use super::checkout_made_report;

#[test]
fn a_checkout_made_names_its_branch_parent_commit_and_paths() {
    let record = CheckoutRecord {
        branch: "refs/heads/work-a".to_string(),
        parent: "refs/heads/main".to_string(),
        base: Oid::parse("abababababababababababababababababababab").unwrap(),
        paths: vec!["deps".to_string(), "edit/a".to_string()],
        actor: "ops".to_string(),
    };
    let text = |value: &str| OutValue::Text(value.to_string());
    assert_eq!(
        checkout_made_report(Path::new("/w/a"), "main", "work-a", &record),
        Report {
            verb: "folder".to_string(),
            exit: ExitCode::Done,
            outcome: "made".to_string(),
            lines: vec![
                "made checkout /w/a on work-a, from main at abababababababababababababababababababab".to_string(),
                "paths deps, edit/a".to_string(),
            ],
            owner: None,
            next: "make your change, then ccwuji save".to_string(),
            fields: vec![
                ("path".to_string(), text("/w/a")),
                ("branch".to_string(), text("work-a")),
                ("parent".to_string(), text("main")),
                ("base".to_string(), text("abababababababababababababababababababab")),
                ("paths".to_string(), OutValue::Texts(vec!["deps".to_string(), "edit/a".to_string()])),
            ],
        }
    );
}
