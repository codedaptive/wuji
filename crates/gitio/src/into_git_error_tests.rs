// codechi:test zut
use crate::into_git_error::IntoGitError;
use crate::GitError;
use ccvcslib::VcsError;

#[test]
fn keeps_git_errors_and_converts_vcs_errors() {
    let error = GitError { args: vec!["status".into()], code: Some(1), stderr: "failed".into() };
    assert_eq!(error.clone().into_git_error(), error);
    assert_eq!(
        VcsError::NotAWorkingCopy.into_git_error(),
        GitError { args: Vec::new(), code: Some(128), stderr: "fatal: not a git repository".into() }
    );
}
