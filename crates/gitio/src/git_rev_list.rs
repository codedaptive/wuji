use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::oid_from_revision::oid_from_revision;
use crate::Git;
use ccvcslib::{GitVcs, Revision, Vcs};
use wuji_types::{GitError, Oid};

pub(crate) fn git_rev_list(git: &Git, base: &Oid, tip: &Oid) -> Result<Vec<Oid>, GitError> {
    GitVcs::default()
        .commits_between(&git.repo, &Revision(base.as_str().to_string()), &Revision(tip.as_str().to_string()))
        .map_err(git_error_from_vcs_error)?
        .into_iter()
        .map(oid_from_revision)
        .collect()
}
