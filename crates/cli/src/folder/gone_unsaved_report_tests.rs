//! gone_unsaved_report: the gone folder named, nothing changed, the request as owner, its --drop as next.

use std::path::Path;

use super::gone_unsaved_report;
use crate::report::{ExitCode, Report};

#[test]
fn gone_unsaved_report_names_the_folder_the_request_and_the_drop() {
    let expected = Report {
        verb: "folder".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![
            "/w/core-task is gone, and its last snapshot holds work its branch lacks".to_string(),
            "nothing changed".to_string(),
        ],
        owner: Some("core/task".to_string()),
        next: "ccwuji folder remove /w/core-task --drop --actor <name>".to_string(),
        fields: Vec::new(),
    };
    assert_eq!(gone_unsaved_report(Path::new("/w/core-task"), "core", "task"), expected);
}
