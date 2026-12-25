// codechi:test zut
use verbs::report::{ExitCode, Report};

use super::checkout_undo_words;

#[test]
fn a_checkouts_undo_asks_whoever_made_the_checkout_and_keeps_its_lines() {
    let report = Report {
        verb: "undo".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec!["output: the zone's coordinator".to_string()],
        owner: Some("the zone's coordinator".to_string()),
        next: "ask the zone's coordinator about refs/heads/work-a".to_string(),
        fields: Vec::new(),
    };
    assert_eq!(
        checkout_undo_words(report.clone()),
        Report {
            owner: Some("whoever made this checkout".to_string()),
            next: "ask whoever made this checkout about refs/heads/work-a".to_string(),
            ..report
        }
    );
}
