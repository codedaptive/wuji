use crate::in_folder::in_folder;
use crate::index_tree_from_outcome::index_tree_from_outcome;
use crate::usable_worktree_path::usable_worktree_path;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;
use wuji_types::{IndexTreeError, Oid};

pub(crate) fn git_index_tree(git: &Git, folder: &Path) -> Result<Oid, IndexTreeError> {
    usable_worktree_path(folder).map_err(IndexTreeError::Git)?;
    index_tree_from_outcome(
        in_folder(folder, || GitVcs::default().index_as_tree(folder)).map_err(IndexTreeError::Git)?,
    )
}
