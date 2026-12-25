//! Git::changed_files: the paths that differ between two commits. It asks ccvcslib's question 2 (`changed_between`)
//! in the repository and converts the answer with paths_from_changes (paths_from_changes_tests.rs).

use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::paths_from_changes::paths_from_changes;
use crate::Git;
use ccvcslib::{GitVcs, Revision, Vcs};
use std::path::PathBuf;
use wuji_types::{GitError, Oid};

impl Git {
    /// Every path added, deleted or changed between `a` and `b`, in git's order, relative to the working copy's root.
    /// Renames are not detected: a moved file shows as its old path deleted and its new path added.
    pub fn changed_files(&self, a: &Oid, b: &Oid) -> Result<Vec<PathBuf>, GitError> {
        Ok(paths_from_changes(GitVcs::default().changed_between(
            &self.repo,
            &Revision(a.as_str().to_string()),
            &Revision(b.as_str().to_string()),
        ).map_err(git_error_from_vcs_error)?))
    }
}
