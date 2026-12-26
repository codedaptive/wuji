// codechi:test rit
//! not_removed_report: a set-aside teardown's MoveRefused is exit 5 naming the folder and the paths in the way, with
//! StepRefused's next; any other error is folder_error_report's.

use std::path::PathBuf;

use wuji_types::FolderError;

use super::not_removed_report;
use verbs::folder::folder_error_report;
use verbs::report::{ExitCode, Report};

#[test]
fn move_refused_is_a_failure_and_other_errors_pass_through() {
    let refused = FolderError::MoveRefused {
        path: PathBuf::from("/w/req"),
        paths: vec![PathBuf::from("src/build/a"), PathBuf::from("src/build/b")],
    };
    assert_eq!(
        not_removed_report("remove", &refused),
        Report {
            verb: "folder".to_string(),
            exit: ExitCode::Failure,
            outcome: "failed".to_string(),
            lines: vec![
                "ccwuji folder remove: /w/req was not removed: local changes are in the way at src/build/a, src/build/b"
                    .to_string()
            ],
            owner: None,
            next: "move what the step names out of the way, then repeat the same command".to_string(),
            fields: Vec::new(),
        }
    );
    let zone = FolderError::ZoneFolder { path: PathBuf::from("/w/zone"), zone: "a1".to_string() };
    let report = not_removed_report("remove", &zone);
    assert_eq!((report.exit, report.outcome.as_str()), (ExitCode::Refused, "refused"));
    assert_eq!(report, folder_error_report("remove", &zone));
}
