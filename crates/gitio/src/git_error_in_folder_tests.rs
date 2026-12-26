// codechi:test zit
use crate::git_error_in_folder::git_error_in_folder;
use ccvcslib::{VcsError, VcsFailure};
use std::cell::Cell;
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
        let named = git_error_in_folder(Path::new("/f"), given, |_| true);
        assert_eq!(named, expected, "{name}");
        if name == "killed" {
            assert!(named.is_killed_by_signal(), "{name}");
        }
    }
    assert!(git_error_in_folder(Path::new("/f"), VcsError::Unavailable, |_| true).is_unavailable(), "unavailable");

    let message = "git could not be started: git in /x: Permission denied (os error 13)";
    let failed_start = || {
        let mut failure = VcsFailure::new(message, None);
        failure.os_error = Some(13);
        VcsError::Failed(failure)
    };
    let mut failed = VcsFailure::new("fatal: bad", Some(1));
    failed.args = vec!["status".into()];
    let cases = [
        ("not a working copy, gone", VcsError::NotAWorkingCopy, false, error(&[], None, "no folder at /f"), None, true),
        ("not a working copy, there", VcsError::NotAWorkingCopy, true, error(&["-C", "/f"], Some(128), "fatal: not a git repository"), None, true),
        ("failed start, gone", failed_start(), false, error(&[], None, "no folder at /f"), None, true),
        ("failed start, there", failed_start(), true, error(&[], None, "git could not be run: git could not be started: git in /x: Permission denied (os error 13)"), Some(message), true),
        ("ordinary failure, gone", VcsError::Failed(failed), false, error(&["-C", "/f", "status"], Some(1), "fatal: bad"), None, false),
    ];
    for (name, given, stands, expected, reason, checked) in cases {
        let did_check = Cell::new(false);
        let named = git_error_in_folder(Path::new("/f"), given, |folder| {
            assert_eq!(folder, Path::new("/f"), "{name}");
            did_check.set(true);
            stands
        });
        assert_eq!(named, expected, "{name}");
        assert_eq!(named.unavailable_reason(), reason, "{name}");
        if reason.is_some() {
            assert_eq!(named.is_no_folder(), None, "{name}");
        }
        assert_eq!(did_check.get(), checked, "{name}");
    }
}
