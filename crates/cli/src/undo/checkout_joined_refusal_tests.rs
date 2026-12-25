// codechi:test zut
use verbs::report::{ExitCode, Report};

use super::checkout_joined_refusal;

#[test]
fn a_checkouts_completed_join_belongs_to_its_parent() {
    assert_eq!(
        checkout_joined_refusal("main", "op-7"),
        Report {
            verb: "undo".to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: vec![
                "op op-7 is a completed join: main holds it now".to_string(),
                "nothing was changed".to_string(),
            ],
            owner: Some("whoever owns main".to_string()),
            next: "ask whoever owns main to back out op op-7".to_string(),
            fields: Vec::new(),
        }
    );
}
