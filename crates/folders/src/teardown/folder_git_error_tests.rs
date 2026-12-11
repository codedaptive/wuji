//! folder_git_error: args without the folder get `-C <folder>` first; args already holding it are kept; an error with
//! no args (git unavailable or stopped, or not a working copy) comes back unchanged, so the unavailable one still
//! answers is_unavailable; the code and stderr are kept in every case.

use std::path::Path;

use gitio::GitError;

use super::folder_git_error;

fn error(args: &[&str]) -> GitError {
    GitError {
        args: args.iter().map(|arg| arg.to_string()).collect(),
        code: Some(128),
        stderr: "fatal: not a git repository".to_string(),
    }
}

fn unavailable() -> GitError {
    GitError {
        args: vec![],
        code: None,
        stderr: "git could not be run".into(),
    }
}

#[test]
fn folder_git_error_names_the_folder_once() {
    let rows: Vec<(&str, GitError, GitError, bool)> = vec![
        (
            "args without the folder",
            error(&["status", "--porcelain=v2"]),
            error(&["-C", "/wt/req/a", "status", "--porcelain=v2"]),
            false,
        ),
        (
            "args already holding the folder",
            error(&["worktree", "remove", "/wt/req/a"]),
            error(&["worktree", "remove", "/wt/req/a"]),
            false,
        ),
        ("unavailable or stopped", unavailable(), unavailable(), true),
        ("not a working copy", error(&[]), error(&[]), false),
    ];
    for (case, given, want, want_unavailable) in rows {
        let got = folder_git_error(Path::new("/wt/req/a"), given);
        assert_eq!(got.is_unavailable(), want_unavailable, "{case}: is_unavailable");
        assert_eq!(got, want, "{case}");
    }
}
