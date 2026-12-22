// codechi:test rit
//! step_why: Git kept as Git, Io kept with its path, kind and text, any other refusal as StepRefused with its text.

use std::io::ErrorKind;
use std::path::PathBuf;

use gitio::GitError;
use oplog::OplogError;

use super::step_why;
use crate::make::FolderError;

/// What the OplogError must be, written out by hand.
#[derive(Debug, PartialEq)]
enum Want {
    Git(GitError),
    Io(PathBuf, ErrorKind, String),
    StepRefused(String),
}

fn seen(e: OplogError) -> Option<Want> {
    match e {
        OplogError::Git(g) => Some(Want::Git(g)),
        OplogError::Io { path, source } => Some(Want::Io(path, source.kind(), source.to_string())),
        OplogError::StepRefused { why } => Some(Want::StepRefused(why)),
        _ => None,
    }
}

fn git_error() -> GitError {
    GitError {
        args: vec!["read-tree".to_string(), "-mu".to_string()],
        code: Some(128),
        stderr: "fatal: index locked".to_string(),
    }
}

#[test]
fn step_why_keeps_git_and_io_and_gives_any_other_refusal_as_its_text() {
    let rows: Vec<(&str, FolderError, Want)> = vec![
        ("git", FolderError::Git(git_error()), Want::Git(git_error())),
        (
            "io",
            FolderError::Io {
                path: PathBuf::from("/wt/a/.wuji-lock"),
                source: std::io::Error::new(ErrorKind::PermissionDenied, "no write".to_string()),
            },
            Want::Io(PathBuf::from("/wt/a/.wuji-lock"), ErrorKind::PermissionDenied, "no write".to_string()),
        ),
        (
            "move refused",
            FolderError::MoveRefused {
                path: PathBuf::from("/wt/a"),
                paths: vec![PathBuf::from("src/a.rs")],
            },
            Want::StepRefused(
                "/wt/a was not moved: local changes are in the way at src/a.rs; nothing changed".to_string(),
            ),
        ),
    ];
    for (case, err, want) in rows {
        assert_eq!(seen(step_why(&err)), Some(want), "{case}");
    }
}
