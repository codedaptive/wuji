// codechi:test zut
use crate::GitError;

#[test]
fn is_pre_push_refusal_reads_the_last_line_of_a_local_hook_refusal() {
    let push = |code, stderr: &str| GitError { args: vec!["push".into()], code, stderr: stderr.into() };
    let refusal = "hook said no\nerror: failed to push some refs to '/tmp/remote.git'";
    let cases = [
        ("hook refusal", push(Some(1), refusal), true),
        ("trailing newline", push(Some(1), "hook said no\nerror: failed to push some refs to '/tmp/remote.git'\n"), true),
        ("wrong exit", push(Some(128), refusal), false),
        ("no exit code", push(None, refusal), false),
        ("later hint", push(Some(1), "error: failed to push some refs to '/tmp/r.git'\nhint: something\n"), false),
        ("missing space", push(Some(1), "error: failed to push some refs to/tmp"), false),
        ("unrelated", push(Some(1), "fatal: Could not read from remote repository.\n"), false),
        ("empty", push(Some(1), ""), false),
    ];
    for (name, error, expected) in cases {
        assert_eq!(error.is_pre_push_refusal(), expected, "{name}");
    }
}
