//! Git::hooks_path: the folder git runs this repository's hooks from. It asks ccvcslib's question 47
//! (`hooks_folder`) in the repository and answers its `folder`, on Windows in Windows' form (windows_form). It only
//! asks git, so it has no unit tests; its callers' integration tests reach it.

use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::windows_form::windows_form;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use std::path::PathBuf;
use wuji_types::GitError;

impl Git {
    /// The absolute hooks folder for `repo`: the common dir's `hooks` unless core.hooksPath sets another; a relative
    /// core.hooksPath is resolved against the top of the worktree `repo` is in (a bare repository: its git dir).
    /// On Windows a backslash for each forward slash.
    pub fn hooks_path(&self) -> Result<PathBuf, GitError> {
        Ok(windows_form(GitVcs::default().hooks_folder(&self.repo).map_err(git_error_from_vcs_error)?.folder))
    }
}
