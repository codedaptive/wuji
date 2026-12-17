// codechi:test zit
use ccvcslib::{Stop, VcsError, VcsFailure};

use crate::GitError;

#[test]
fn is_unavailable_only_for_the_unavailable_conversion() {
    let failure = VcsFailure::new("git could not be run", Some(1));
    let cases = [
        ("unavailable", GitError::from(VcsError::Unavailable), true),
        (
            "stopped",
            GitError::from(VcsError::Stopped { stop: Stop::DeadlinePassed, locks_left: Vec::new() }),
            true,
        ),
        ("not a working copy", GitError::from(VcsError::NotAWorkingCopy), false),
        (
            "same text with an exit code",
            GitError::from(VcsError::Failed(failure)),
            false,
        ),
        (
            "same text with args",
            GitError { args: vec!["version".into()], code: None, stderr: "git could not be run".into() },
            false,
        ),
        ("other refusal text", GitError::refusal(Vec::new(), "not a revision id"), false),
        ("text with a trailing newline", GitError::refusal(Vec::new(), "git could not be run\n"), false),
        (
            "reason form",
            GitError::refusal(Vec::new(), "git could not be run: git could not be started: git in /x: denied"),
            true,
        ),
        (
            "reason form with args",
            GitError::refusal(vec!["status".into()], "git could not be run: git could not be started: denied"),
            false,
        ),
        (
            "reason form with a code",
            GitError { args: Vec::new(), code: Some(1), stderr: "git could not be run: denied".into() },
            false,
        ),
        ("prefix without the space", GitError::refusal(Vec::new(), "git could not be run:denied"), false),
    ];
    for (name, error, expected) in cases {
        assert_eq!(error.is_unavailable(), expected, "{name}");
    }
}
