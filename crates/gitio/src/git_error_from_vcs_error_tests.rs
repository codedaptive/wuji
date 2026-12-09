use ccvcslib::{Stop, VcsError, VcsFailure};
use std::path::PathBuf;

use crate::GitError;

/// A row: its name, the error, and the GitError's expected args, code and stderr.
type Case = (&'static str, VcsError, &'static [&'static str], Option<i32>, &'static str);

#[test]
fn converts_vcs_errors() {
    let failed = |message: &str, exit_status, args: &[&str], signal| {
        let mut failure = VcsFailure::new(message, exit_status);
        failure.args = args.iter().map(|arg| (*arg).to_string()).collect();
        failure.signal = signal;
        VcsError::Failed(failure)
    };
    let cases: [Case; 9] = [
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
    ];
    for (name, input, args, code, stderr) in cases {
        let actual = GitError::from(input);
        assert_eq!(actual.args, args, "{name}");
        assert_eq!(actual.code, code, "{name}");
        assert_eq!(actual.stderr, stderr, "{name}");
    }
}
