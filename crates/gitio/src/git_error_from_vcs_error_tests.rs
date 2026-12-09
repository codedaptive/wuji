use ccvcslib::{Stop, VcsError, VcsFailure};
use std::path::PathBuf;

use crate::GitError;

#[test]
fn converts_vcs_errors() {
    let failed = |message: &str, exit_status| {
        let mut failure = VcsFailure::from(message);
        failure.exit_status = exit_status;
        VcsError::Failed(failure)
    };
    let cases = [
        ("git failure", failed("fatal: bad object\n", Some(128)), Some(128), "fatal: bad object\n"),
        ("crate refusal", failed("not a revision id", None), None, "not a revision id"),
        ("not a working copy", VcsError::NotAWorkingCopy, Some(128), "fatal: not a git repository"),
        ("unavailable", VcsError::Unavailable, None, "git could not be run"),
        (
            "stopped",
            VcsError::Stopped { stop: Stop::Cancelled, locks_left: Vec::new() },
            None,
            "git could not be run",
        ),
        (
            "stopped with locks left",
            VcsError::Stopped {
                stop: Stop::DeadlinePassed,
                locks_left: vec![PathBuf::from("/repo/.git/index.lock")],
            },
            None,
            "git could not be run",
        ),
    ];
    for (name, input, code, stderr) in cases {
        let actual = GitError::from(input);
        assert_eq!(actual.args, Vec::<String>::new(), "{name}");
        assert_eq!(actual.code, code, "{name}");
        assert_eq!(actual.stderr, stderr, "{name}");
    }
}
