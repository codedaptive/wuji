use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use ccvcslib::VcsError;
use wuji_types::GitError;

pub(crate) trait IntoGitError {
    fn into_git_error(self) -> GitError;
}

impl IntoGitError for GitError {
    fn into_git_error(self) -> GitError {
        self
    }
}

impl IntoGitError for VcsError {
    fn into_git_error(self) -> GitError {
        git_error_from_vcs_error(self)
    }
}
