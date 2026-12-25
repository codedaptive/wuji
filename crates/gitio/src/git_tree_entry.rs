use crate::git_tree_entry_typed::git_tree_entry_typed;
use crate::Git;
use std::path::Path;
use wuji_types::{GitError, Oid};

pub(crate) fn git_tree_entry(git: &Git, tree: &Oid, path: &Path) -> Result<Option<Oid>, GitError> {
    git_tree_entry_typed(git, tree, path).map_err(GitError::from)
}
