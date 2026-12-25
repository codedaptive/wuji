//! Git::maintenance: pack the repository's loose objects. It asks ccvcslib's question 70 (`pack_store`) in the
//! repository.

use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use wuji_types::GitError;

impl Git {
    /// Runs git's gc task on this repository (from any of its worktrees), with no time limit. Ok also when another
    /// maintenance holds the repository's maintenance lock: git then skips the run silently, so Ok does not prove
    /// objects were packed. Not a repository is git's error.
    pub fn maintenance(&self) -> Result<(), GitError> {
        GitVcs::default().pack_store(&self.repo).map_err(git_error_from_vcs_error)
    }
}
