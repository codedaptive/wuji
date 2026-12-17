// codechi:test rit
//! git_error_from_join: Git passes through unchanged; another refusal becomes its text as stderr.

use super::git_error_from_join;
use gitio::{GitError, Oid};
use join::JoinError;

#[test]
fn git_passes_through_and_another_refusal_is_its_text() {
    let onto = Oid::parse("5555555555555555555555555555555555555555").unwrap();
    let failed = GitError { args: vec!["merge-tree".into()], code: Some(128), stderr: "fatal: bad".into() };
    let rows = [
        ("git", JoinError::Git(failed.clone()), failed),
        (
            "onto missing",
            JoinError::OntoMissing(onto),
            GitError {
                args: vec![],
                code: None,
                stderr: "onto commit 5555555555555555555555555555555555555555 does not exist, so merge attributes \
                         cannot be read from it"
                    .into(),
            },
        ),
        (
            "tip missing",
            JoinError::TipMissing("refs/heads/gone".into()),
            GitError { args: vec![], code: None, stderr: "tip refs/heads/gone does not exist".into() },
        ),
    ];
    for (name, error, expected) in rows {
        assert_eq!(git_error_from_join(error), expected, "{name}");
    }
}
