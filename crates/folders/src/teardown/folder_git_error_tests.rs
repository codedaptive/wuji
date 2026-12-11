//! folder_git_error: args without the folder get `-C <folder>` first; args already holding it are kept; the code and
//! stderr are kept in both.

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

#[test]
fn folder_git_error_names_the_folder_once() {
    let rows: Vec<(&str, GitError, GitError)> = vec![
        (
            "args without the folder",
            error(&["status", "--porcelain=v2"]),
            error(&["-C", "/wt/req/a", "status", "--porcelain=v2"]),
        ),
        (
            "args already holding the folder",
            error(&["worktree", "remove", "/wt/req/a"]),
            error(&["worktree", "remove", "/wt/req/a"]),
        ),
    ];
    for (case, given, want) in rows {
        assert_eq!(folder_git_error(Path::new("/wt/req/a"), given), want, "{case}");
    }
}
