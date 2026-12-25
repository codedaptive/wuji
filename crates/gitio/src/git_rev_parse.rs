use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::oid_from_revision::oid_from_revision;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use wuji_types::{GitError, Oid};

pub(crate) fn git_rev_parse(git: &Git, rev: &str) -> Result<Option<Oid>, GitError> {
    GitVcs::default().resolve_revision(&git.repo, rev)
        .map_err(git_error_from_vcs_error)?
        .map(oid_from_revision).transpose()
}
