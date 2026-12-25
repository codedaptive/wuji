use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::oid_from_revision::oid_from_revision;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use wuji_types::{GitError, Oid};

pub(crate) fn git_write_blob(git: &Git, bytes: &[u8]) -> Result<Oid, GitError> {
    oid_from_revision(GitVcs::default().write_blob(&git.repo, bytes).map_err(git_error_from_vcs_error)?)
}
