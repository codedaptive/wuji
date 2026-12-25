// codechi:test zut
use crate::into_git_error::IntoGitError;
use wuji_types::GitError;

#[test]
fn keeps_git_errors() {
    let error = GitError { args: vec!["status".into()], code: Some(1), stderr: "failed".into() };
    assert_eq!(error.clone().into_git_error(), error);
}
