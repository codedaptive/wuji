// codechi:test zut
use std::path::{Path, PathBuf};

use verbs::report::{ExitCode, OutValue, Report};

use super::left_behind_report;

#[test]
fn a_checkout_left_behind_names_its_branch_and_each_file_in_the_way() {
    let paths = [PathBuf::from("src/a.rs"), PathBuf::from("src/b.rs")];
    assert_eq!(
        left_behind_report("save", Path::new("/w/a"), "work-a", &paths),
        Report {
            verb: "save".to_string(),
            exit: ExitCode::Refused,
            outcome: "left-behind".to_string(),
            lines: vec![
                "/w/a is behind work-a: a join moved work-a and the folder's files have not followed yet".to_string(),
                "src/a.rs".to_string(),
                "src/b.rs".to_string(),
            ],
            owner: Some("whoever works in /w/a".to_string()),
            next: "repeat this command: the folder finishes its move first".to_string(),
            fields: vec![
                ("folder".to_string(), OutValue::Text("/w/a".to_string())),
                ("branch".to_string(), OutValue::Text("work-a".to_string())),
                ("paths".to_string(), OutValue::Texts(vec!["src/a.rs".to_string(), "src/b.rs".to_string()])),
            ],
        }
    );
}
