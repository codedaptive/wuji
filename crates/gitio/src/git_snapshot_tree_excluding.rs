use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::excludes_for_vcs::excludes_for_vcs;
use crate::oid_from_revision::oid_from_revision;
use crate::Git;
use ccvcslib::{GitVcs, Revision, Vcs};
use wuji_types::{Exclude, GitError, Oid};

pub(crate) fn git_snapshot_tree_excluding(git: &Git, base: &Oid, excludes: &[Exclude]) -> Result<Oid, GitError> {
    oid_from_revision(GitVcs::default().files_as_tree(
        &git.repo,
        &Revision(base.as_str().to_string()),
        &excludes_for_vcs(excludes),
    ).map_err(git_error_from_vcs_error)?)
}
