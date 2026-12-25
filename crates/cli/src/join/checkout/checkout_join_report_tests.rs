// codechi:test zut
use verbs::report::{ExitCode, OutValue, Report};
use wuji_types::{Oid, SaveOutcome};

use super::checkout_join_report;
use crate::join::AnswerPart;

const HEAD: &str = "4444444444444444444444444444444444444444";

fn text(name: &str, value: &str) -> (String, OutValue) {
    (name.to_string(), OutValue::Text(value.to_string()))
}

#[test]
fn a_checkouts_join_names_branch_and_parent_and_ends_with_each_checkout_not_moved() {
    let save = SaveOutcome {
        commit: Oid::parse(HEAD).unwrap(),
        tree: Oid::parse(&"5".repeat(40)).unwrap(),
        written: false,
        change_id: None,
        refused: vec![],
        saved: vec![],
    };
    let answer = AnswerPart {
        lines: vec!["joined: work-p moved forward".to_string()],
        fields: vec![text("to", HEAD)],
        exit: ExitCode::Done,
        outcome: "joined",
        next: "nothing to do: the checkout is on its parent",
    };
    let not_followed = vec!["checkout /w/p not moved: git could not read its index".to_string()];
    assert_eq!(
        checkout_join_report("work-c", "work-p", &save, None, answer, not_followed),
        Report {
            verb: "join".to_string(),
            exit: ExitCode::Done,
            outcome: "joined".to_string(),
            lines: vec![
                "no unsaved work".to_string(),
                "joined: work-p moved forward".to_string(),
                "checkout /w/p not moved: git could not read its index".to_string(),
            ],
            owner: None,
            next: "nothing to do: the checkout is on its parent".to_string(),
            fields: vec![
                text("branch", "work-c"),
                text("parent", "work-p"),
                ("finished_move_from".to_string(), OutValue::Null),
                ("finished_move_to".to_string(), OutValue::Null),
                text("saved_commit", HEAD),
                ("saved_written".to_string(), OutValue::Bool(false)),
                ("change_id".to_string(), OutValue::Null),
                ("refused".to_string(), OutValue::Texts(vec![])),
                ("saved".to_string(), OutValue::Raw(vec![])),
                text("to", HEAD),
            ],
        }
    );
}
