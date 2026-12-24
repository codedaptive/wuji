// codechi:test zut
use crate::GitError;

#[test]
fn is_unreachable_reads_git_could_not_reach_the_remote() {
    let push = |code, stderr: &str| GitError { args: vec!["push".into()], code, stderr: stderr.into() };
    let unknown = "fatal: 'nosuchremote' does not appear to be a git repository\nfatal: Could not read from remote repository.\n";
    let cases = [
        (
            "missing path",
            push(Some(128), "fatal: '/no/such/path' does not appear to be a git repository\nfatal: Could not read from remote repository.\n\nPlease make sure you have the correct access rights\nand the repository exists.\n"),
            true,
        ),
        ("unknown name", push(Some(128), unknown), true),
        (
            "connection refused",
            push(Some(128), "fatal: unable to access 'http://127.0.0.1:1/none.git/': Failed to connect to 127.0.0.1 port 1 after 0 ms: Could not connect to server\n"),
            true,
        ),
        ("wrong exit", push(Some(1), unknown), false),
        ("no exit code", push(None, unknown), false),
        ("helper aborted", push(Some(128), "fatal: remote helper 'foo' aborted session\n"), false),
        ("missing quote", push(Some(128), "fatal: unable to access the remote\n"), false),
        ("empty", push(Some(128), ""), false),
    ];
    for (name, error, expected) in cases {
        assert_eq!(error.is_unreachable(), expected, "{name}");
    }
}
