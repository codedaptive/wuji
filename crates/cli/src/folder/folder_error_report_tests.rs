//! folder_error_report: a failure folder_refusal answers keeps folder_refusal's next, not failure_report's.

use std::path::PathBuf;

use folders::FolderError;

use super::folder_error_report;
use crate::report::{ExitCode, Report};

#[test]
fn a_failure_keeps_folder_refusals_next() {
    let rows = [
        (
            FolderError::StepRefused { why: "git worktree remove: contains untracked files".to_string() },
            "ccwuji folder remove: refused by its step: git worktree remove: contains untracked files",
            "move what the step names out of the way, then repeat the same command",
        ),
        (
            FolderError::Io { path: PathBuf::from("/w/a"), source: std::io::Error::other("disk gone") },
            "ccwuji folder remove: /w/a: disk gone",
            "repeat the same command",
        ),
    ];
    for (error, line, next) in rows {
        assert_eq!(
            folder_error_report("remove", &error),
            Report {
                verb: "folder".to_string(),
                exit: ExitCode::Failure,
                outcome: "failed".to_string(),
                lines: vec![line.to_string()],
                owner: None,
                next: next.to_string(),
                fields: Vec::new(),
            },
            "{error:?}"
        );
    }
}
