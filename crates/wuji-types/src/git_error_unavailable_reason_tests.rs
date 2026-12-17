// codechi:test zut
use crate::GitError;

#[test]
fn unavailable_reason_only_for_the_reason_form() {
    let reason = "git could not be started: git in /x: Permission denied (os error 13)";
    let cases = [
        ("bare unavailable", GitError::refusal(Vec::new(), "git could not be run"), None),
        (
            "reason",
            GitError::refusal(
                Vec::new(),
                "git could not be run: git could not be started: git in /x: Permission denied (os error 13)",
            ),
            Some(reason),
        ),
        (
            "prefix form with args",
            GitError::refusal(
                vec!["status".into()],
                "git could not be run: git could not be started: git in /x: Permission denied (os error 13)",
            ),
            None,
        ),
        ("other refusal", GitError::refusal(Vec::new(), "not a revision id"), None),
    ];
    for (name, error, expected) in cases {
        assert_eq!(error.unavailable_reason(), expected, "{name}");
    }
}
