// codechi:test zut
use std::path::Path;

use verbs::report::{ExitCode, OutValue, Report};

use super::parent_unsaved_report;

#[test]
fn a_checkout_on_the_parent_with_unsaved_changes_is_told_to_save() {
    assert_eq!(
        parent_unsaved_report("work-p", Path::new("/w/p")),
        Report {
            verb: "join".to_string(),
            exit: ExitCode::Refused,
            outcome: "checked-out".to_string(),
            lines: vec![
                "work-p is checked out in checkout /w/p, which has unsaved changes, so moving it would leave them \
                 behind the branch"
                    .to_string(),
            ],
            owner: Some("whoever works in /w/p".to_string()),
            next: "cd /w/p && ccwuji save, then repeat the same command".to_string(),
            fields: vec![
                ("branch".to_string(), OutValue::Text("work-p".to_string())),
                ("checked_out".to_string(), OutValue::Texts(vec!["/w/p".to_string()])),
            ],
        }
    );
}
