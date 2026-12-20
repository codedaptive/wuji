// codechi:test zut
use crate::GitError;

#[test]
fn is_unavailable_only_for_the_unavailable_conversion() {
    let cases = [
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
