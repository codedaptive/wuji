// codechi:test zut
use std::path::PathBuf;

use verbs::report::{ExitCode, OutValue, Report};
use wuji_types::{Oid, SaveOutcome, SavedChange, SavedPath};

use super::checkout_save_report;
use crate::join::{MoveCause, PendingMove};

const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";
const OLD: &str = "1111111111111111111111111111111111111111";
const NEW: &str = "2222222222222222222222222222222222222222";

fn outcome() -> SaveOutcome {
    SaveOutcome {
        commit: Oid::parse(COMMIT).unwrap(),
        tree: Oid::parse(OLD).unwrap(),
        written: true,
        change_id: None,
        refused: Vec::new(),
        saved: vec![SavedPath { path: PathBuf::from("src/a.rs"), change: SavedChange::Modified }],
    }
}

#[test]
fn a_checkout_save_names_its_branch_and_no_change_id_or_request() {
    assert_eq!(
        checkout_save_report("work-a", &outcome(), None, None, None),
        Report {
            verb: "save".to_string(),
            exit: ExitCode::Done,
            outcome: "saved".to_string(),
            lines: vec![format!("saved commit {COMMIT} on work-a"), "modified src/a.rs".to_string()],
            owner: None,
            next: "ccwuji join".to_string(),
            fields: vec![
                ("finished_move_from".to_string(), OutValue::Null),
                ("finished_move_to".to_string(), OutValue::Null),
                ("commit".to_string(), OutValue::Text(COMMIT.to_string())),
                ("written".to_string(), OutValue::Bool(true)),
                ("change_id".to_string(), OutValue::Null),
                ("refused".to_string(), OutValue::Texts(Vec::new())),
                ("cap".to_string(), OutValue::Null),
                (
                    "saved".to_string(),
                    OutValue::Raw(vec!["{\"path\":\"src/a.rs\",\"change\":\"modified\"}".to_string()]),
                ),
            ],
        }
    );
}

#[test]
fn a_checkout_save_says_first_that_it_finished_the_move() {
    let left = PendingMove {
        request_ref: "refs/heads/work-a".to_string(),
        old: Oid::parse(OLD).unwrap(),
        new: Oid::parse(NEW).unwrap(),
        op_id: "op-1".to_string(),
        folder_tree: None,
        cause: MoveCause::Rebase,
    };
    let report = checkout_save_report("work-a", &outcome(), None, Some(&left), None);
    assert_eq!(
        report.lines[0],
        format!("the folder stands at work-a's tip, where a join moved it: {OLD} -> {NEW}")
    );
    assert_eq!(report.lines[1], format!("saved commit {COMMIT} on work-a"));
    assert_eq!(
        report.fields[..2],
        [
            ("finished_move_from".to_string(), OutValue::Text(OLD.to_string())),
            ("finished_move_to".to_string(), OutValue::Text(NEW.to_string())),
        ]
    );
}
