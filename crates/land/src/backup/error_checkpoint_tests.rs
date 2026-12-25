// codechi:test zut
use super::error_checkpoint;
use wuji_types::{BranchPush::*, GitError};

#[test]
fn follows_the_git_error_readings() {
    for (case, stderr, unreachable, pre_push, expected) in [
        ("unreachable", "one\ntwo\nlast\n", true, false, Unreachable { reason: "one\ntwo\nlast".into() }),
        ("two lines", "fatal: a\nfatal: b\n", true, false, Unreachable { reason: "fatal: a\nfatal: b".into() }),
        ("crlf", "x\r\n", true, false, Unreachable { reason: "x".into() }),
        ("no line break", "x", true, false, Unreachable { reason: "x".into() }),
        ("only the last break", "x\n\n", true, false, Unreachable { reason: "x\n".into() }),
        ("pre-push", "one\ntwo\nlast\n", false, true, LocalHookRefused { output: vec!["one".into(), "two".into()] }),
        ("other", "one\ntwo\nlast\n", false, false, Failed { reason: "git push: exit code 1: one\ntwo\nlast".into() }),
    ] {
        let error = GitError { args: vec!["push".into()], code: Some(1), stderr: stderr.into() };
        assert_eq!(error_checkpoint(&error, unreachable, pre_push), expected, "{case}");
    }
}
