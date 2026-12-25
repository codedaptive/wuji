use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::oid_from_revision::oid_from_revision;
use crate::Git;
use ccvcslib::{GitVcs, Revision, Vcs};
use wuji_types::{GitError, Oid};

pub(crate) fn git_merge_base(git: &Git, a: &Oid, b: &Oid) -> Result<Option<Oid>, GitError> {
    GitVcs::default()
        .merge_base(&git.repo, &Revision(a.as_str().to_string()), &Revision(b.as_str().to_string()))
        .map_err(git_error_from_vcs_error)?
        .map(oid_from_revision)
        .transpose()
}
