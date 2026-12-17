// codechi:test zit
use ccvcslib::{Stop, VcsError, VcsFailure};
use std::path::PathBuf;

use crate::git_error_from_vcs_error::git_error_from_vcs_error;

/// A row: its name, the error, and the GitError's expected args, code and stderr.
type Case = (&'static str, VcsError, &'static [&'static str], Option<i32>, &'static str);

#[test]
fn converts_vcs_errors() {
    let failure = |message: &str, exit_status, args: &[&str], signal, os_error| {
        let mut failure = VcsFailure::new(message, exit_status);
        failure.args = args.iter().map(|arg| (*arg).to_string()).collect();
        failure.signal = signal;
        failure.os_error = os_error;
        VcsError::Failed(failure)
    };
    let failed = |message: &str, exit_status, args: &[&str], signal| failure(message, exit_status, args, signal, None);
    let not_started = "git could not be started: git in /x: Permission denied (os error 13)";
    let cases: [Case; 12] = [
        ("git failure", failed("fatal: bad object\n", Some(128), &[], None), &[], Some(128), "fatal: bad object\n"),
        ("crate refusal", failed("not a revision id", None, &[], None), &[], None, "not a revision id"),
        ("not a working copy", VcsError::NotAWorkingCopy, &[], Some(128), "fatal: not a git repository"),
        ("unavailable", VcsError::Unavailable, &[], None, "git could not be run"),
        (
            "stopped",
            VcsError::Stopped { stop: Stop::Cancelled, locks_left: Vec::new() },
            &[],
            None,
            "git could not be run",
        ),
        (
            "stopped with locks left",
            VcsError::Stopped {
                stop: Stop::DeadlinePassed,
                locks_left: vec![PathBuf::from("/repo/.git/index.lock")],
            },
            &[],
            None,
            "git could not be run",
        ),
        (
            "git failure with args",
            failed("fatal: bad object\n", Some(128), &["cat-file", "-t", "abc"], None),
            &["cat-file", "-t", "abc"],
            Some(128),
            "fatal: bad object\n",
        ),
        (
            "killed git",
            failed("error: partial", None, &["read-tree", "-m", "a", "b"], Some(9)),
            &["read-tree", "-m", "a", "b"],
            None,
            "error: partial; git read-tree -m a b was stopped by signal 9",
        ),
        (
            "killed git, no words",
            failed("", None, &["write-tree"], Some(15)),
            &["write-tree"],
            None,
            "git write-tree was stopped by signal 15",
        ),
        (
            "git that would not start",
            failure(not_started, None, &["status", "--porcelain"], None, Some(13)),
            &[],
            None,
            "git could not be run: git could not be started: git in /x: Permission denied (os error 13)",
        ),
        (
            "git that would not start, tried 3 times",
            failure(
                "git could not be started: git in /x: Resource temporarily unavailable (os error 35) (tried 3 times)",
                None,
                &["status"],
                None,
                Some(35),
            ),
            &[],
            None,
            "git could not be run: git could not be started: git in /x: Resource temporarily unavailable (os error 35) \
             (tried 3 times)",
        ),
        (
            "same message, no os error",
            failed(not_started, None, &["status", "--porcelain"], None),
            &["status", "--porcelain"],
            None,
            "git could not be started: git in /x: Permission denied (os error 13)",
        ),
    ];
    for (name, input, args, code, stderr) in cases {
        let actual = git_error_from_vcs_error(input);
        assert_eq!(actual.args, args, "{name}");
        assert_eq!(actual.code, code, "{name}");
        assert_eq!(actual.stderr, stderr, "{name}");
    }
}

#[test]
fn identifies_unavailable_vcs_errors() {
    for (input, expected) in [
        (VcsError::Unavailable, true),
        (VcsError::Stopped { stop: Stop::DeadlinePassed, locks_left: Vec::new() }, true),
        (VcsError::NotAWorkingCopy, false),
        (VcsError::Failed(VcsFailure::new("git could not be run", Some(1))), false),
    ] {
        let error = git_error_from_vcs_error(input);
        assert_eq!(error.is_unavailable(), expected, "{error:?}");
    }
}
