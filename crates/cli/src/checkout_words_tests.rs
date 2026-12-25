// codechi:test zut
use verbs::report::{repeat_head_refusal, Report};

use crate::checkout_words;

#[test]
fn a_checkouts_owner_and_next_name_the_checkout_and_its_lines_stay() {
    let report = Report {
        owner: Some("this request".to_string()),
        ..repeat_head_refusal("save", vec!["output: this request".to_string()])
    };
    let worded = checkout_words(report.clone());
    assert_eq!(
        worded,
        Report {
            owner: Some("this checkout".to_string()),
            next: "check out the checkout's branch in the folder, then repeat the same command".to_string(),
            ..report
        }
    );
}
