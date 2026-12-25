// codechi:test zit
use crate::git_error_in_folder::git_error_in_folder;
use ccvcslib::VcsError;
use std::path::Path;
use wuji_types::GitError;

fn error(args: &[&str], code: Option<i32>, stderr: &str) -> GitError {
    GitError { args: args.iter().map(|arg| arg.to_string()).collect(), code, stderr: stderr.into() }
}

#[test]
fn git_error_in_folder_names_the_folder_only_where_git_ran() {
    let killed = "git write-tree was stopped by signal 9";
    let cases = [
        (
            "failed",
            error(&["status"], Some(1), "fatal: bad"),
            error(&["-C", "/f", "status"], Some(1), "fatal: bad"),
        ),
        (
            "not a working copy",
            error(&[], Some(128), "fatal: not a git repository"),
            error(&["-C", "/f"], Some(128), "fatal: not a git repository"),
        ),
        ("refusal", error(&[], None, "not cone mode"), error(&[], None, "not cone mode")),
        ("killed", error(&["write-tree"], None, killed), error(&["-C", "/f", "write-tree"], None, killed)),
    ];
    for (name, given, expected) in cases {
        let named = git_error_in_folder(Path::new("/f"), given);
        assert_eq!(named, expected, "{name}");
        if name == "killed" {
            assert!(named.is_killed_by_signal(), "{name}");
        }
    }
    assert!(git_error_in_folder(Path::new("/f"), VcsError::Unavailable).is_unavailable(), "unavailable");
}
