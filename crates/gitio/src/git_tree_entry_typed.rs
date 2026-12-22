use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::tree_entry_blob::tree_entry_blob;
use crate::{Git, Oid, TreeEntryError};
use ccvcslib::{GitVcs, Revision, Vcs};
use std::path::Path;

impl Git {
    pub fn tree_entry_typed(&self, tree: &Oid, path: &Path) -> Result<Option<Oid>, TreeEntryError> {
        let entry = GitVcs::default()
            .tree_entry(&self.repo, &Revision(tree.as_str().to_string()), path)
            .map_err(|error| TreeEntryError::Git(git_error_from_vcs_error(error)))?;
        tree_entry_blob(entry, path)
    }
}
