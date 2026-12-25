use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::Git;
use ccvcslib::{GitVcs, Revision, Vcs};
use wuji_types::{GitError, Oid};

pub(crate) fn git_is_ancestor(git: &Git, a: &Oid, b: &Oid) -> Result<bool, GitError> {
    GitVcs::default().is_ancestor(
        &git.repo,
        &Revision(a.as_str().to_string()),
        &Revision(b.as_str().to_string()),
    ).map_err(git_error_from_vcs_error)
}
