use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use std::path::PathBuf;
use wuji_types::{git_path, GitError};

pub(crate) fn git_common_dir(git: &Git) -> Result<PathBuf, GitError> {
    let shared = GitVcs::default().shared_store(&git.repo).map_err(git_error_from_vcs_error)?;
    shared
        .canonicalize()
        .map(|canonical| git_path(&canonical))
        .map_err(|error| GitError::refusal(Vec::new(), format!("cannot resolve {shared:?}: {error}")))
}
