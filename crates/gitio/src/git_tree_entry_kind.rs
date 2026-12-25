//! Git::tree_entry_kind: the kind of the entry a path names in a tree. It asks ccvcslib's question 46 (`tree_entry`)
//! in the repository and converts the kind with tree_entry_kind_from_revision_entry_kind. It only asks git, so it has
//! no unit tests; its integration test (tests/typed/tree_entry_kind.rs) reaches it.

use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::tree_entry_kind_from_revision_entry_kind::tree_entry_kind_from_revision_entry_kind;
use crate::Git;
use ccvcslib::{GitVcs, Revision, Vcs};
use std::path::Path;
use wuji_types::{GitError, Oid, TreeEntryKind};

impl Git {
    /// The kind of the entry at `path`, taken from the root of `tree` (a tree or commit id), or None when the tree has
    /// no such path. A file, an executable file and a link are each their own kind. Question 46's refusals (a path
    /// that is empty, ends with `/` or holds a NUL, before git runs; an unknown id, with git's exit code) are
    /// GitErrors, as GitError::from reads them.
    pub fn tree_entry_kind(&self, tree: &Oid, path: &Path) -> Result<Option<TreeEntryKind>, GitError> {
        let entry = GitVcs::default().tree_entry(&self.repo, &Revision(tree.as_str().to_string()), path)
            .map_err(git_error_from_vcs_error)?;
        Ok(entry.map(|entry| tree_entry_kind_from_revision_entry_kind(entry.kind)))
    }
}
