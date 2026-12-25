use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::oid_from_revision::oid_from_revision;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use wuji_types::{GitError, Oid};

pub(crate) fn git_read_ref(git: &Git, refname: &str) -> Result<Option<Oid>, GitError> {
    GitVcs::default().ref_value(&git.repo, refname)
        .map_err(git_error_from_vcs_error)?
        .map(oid_from_revision).transpose()
}
