// codechi:test zut

use wuji_types::GitError;

use super::git_failure_line;

#[test]
fn git_failure_line_cases() {
    for (git, expected) in [
        (
            GitError {
                args: vec!["push".into(), "--atomic".into(), "origin".into()],
                code: Some(1),
                stderr: "  error: failed to push\nmore\n".into(),
            },
            "git push --atomic origin exited 1: error: failed to push",
        ),
        (
            GitError { args: vec!["fetch".into()], code: None, stderr: "".into() },
            "git fetch exited with no exit code: ",
        ),
    ] {
        assert_eq!(git_failure_line(&git), expected, "{git:?}");
    }
}
