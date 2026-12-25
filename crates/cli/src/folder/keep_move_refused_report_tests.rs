// codechi:test rit
//! keep_move_refused_report: files in the way after keep's op are exit 3 naming the branch's move first, as kept now
//! or kept before; any other error is folder_error_report's under keep.

use std::path::PathBuf;

use folders::FolderError;
use wuji_types::Oid;

use super::keep_move_refused_report;
use crate::report::{ExitCode, Report};

const OLD: &str = "1111111111111111111111111111111111111111";
const NEW: &str = "2222222222222222222222222222222222222222";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).expect("a valid oid")
}

fn refused(first: &str) -> Report {
    Report {
        verb: "folder".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![
            first.to_string(),
            "the request folder could not move; these files stand in the way:".to_string(),
            "  src/a.rs".to_string(),
            "  notes.txt".to_string(),
            "the request branch already stands at attempt 2's tip; ccwuji folder keep 2 finishes the move".to_string(),
        ],
        owner: Some("this request's folder".to_string()),
        next: "move those files out of the way, then ccwuji folder keep 2".to_string(),
        fields: Vec::new(),
    }
}

#[test]
fn a_refused_move_names_the_keep_done_and_the_files() {
    let move_refused = FolderError::MoveRefused {
        path: PathBuf::from("/w/task"),
        paths: vec![PathBuf::from("src/a.rs"), PathBuf::from("notes.txt")],
    };
    let step = FolderError::StepRefused { why: "git read-tree: index locked".to_string() };
    let rows = [
        (
            "kept now",
            &move_refused,
            false,
            refused(
                "kept attempt 2: the request branch moved from 1111111111111111111111111111111111111111 to \
                 2222222222222222222222222222222222222222; the attempt folders are removed",
            ),
        ),
        (
            "kept before",
            &move_refused,
            true,
            refused(
                "attempt 2 was kept before: the request branch had moved from 1111111111111111111111111111111111111111 \
                 to 2222222222222222222222222222222222222222",
            ),
        ),
        (
            "another error",
            &step,
            false,
            Report {
                verb: "folder".to_string(),
                exit: ExitCode::Failure,
                outcome: "failed".to_string(),
                lines: vec!["ccwuji folder keep: refused by its step: git read-tree: index locked".to_string()],
                owner: None,
                next: "move what the step names out of the way, then repeat the same command".to_string(),
                fields: Vec::new(),
            },
        ),
    ];
    for (name, error, finished, expected) in rows {
        assert_eq!(keep_move_refused_report(2, &oid(OLD), &oid(NEW), finished, error), expected, "{name}");
    }
}
