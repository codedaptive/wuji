use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::paths_from_changes::paths_from_changes;
use crate::Git;
use ccvcslib::{GitVcs, Revision, Vcs};
use std::path::PathBuf;
use wuji_types::{GitError, Oid};

pub(crate) fn git_changed_files(git: &Git, a: &Oid, b: &Oid) -> Result<Vec<PathBuf>, GitError> {
    Ok(paths_from_changes(GitVcs::default().changed_between(
        &git.repo,
        &Revision(a.as_str().to_string()),
        &Revision(b.as_str().to_string()),
    ).map_err(git_error_from_vcs_error)?))
}
