//! release_paused_report: a paused join refuses the release, nothing moved, next the release once it is resolved.

use std::path::Path;

use super::release_paused_report;
use crate::report::{ExitCode, Report};

#[test]
fn release_paused_report_names_the_pause_and_the_repeat() {
    assert_eq!(
        release_paused_report(Path::new("/w/task")),
        Report {
            verb: "folder".to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: vec!["its join is paused on a conflict".to_string(), "nothing moved".to_string()],
            owner: Some("the request in /w/task".to_string()),
            next: "ccwuji folder release /w/task --actor <name> once that join is resolved".to_string(),
            fields: Vec::new(),
        }
    );
}
