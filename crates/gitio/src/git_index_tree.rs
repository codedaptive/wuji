//! Git::index_tree: the tree a folder's own index holds, with a typed refusal naming unmerged paths. It asks
//! ccvcslib's question 58 (`index_as_tree`) in the folder and converts the answer (index_tree_from_outcome).

use crate::in_folder::in_folder;
use crate::index_tree_from_outcome::index_tree_from_outcome;
use crate::usable_worktree_path::usable_worktree_path;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;
use wuji_types::{IndexTreeError, Oid};

impl Git {
    /// The id of the tree the index of `folder`, a worktree of this repository, holds, written from a copy of that
    /// index. Only the index is read: unstaged edits are not in the tree, and the same index gives the same id. No
    /// ref moves, the folder's index and files are untouched, and the objects written are trees. A folder with no
    /// index file yet gives git's empty tree.
    ///
    /// An index with unmerged entries is Unmerged, each path once, full from the top of the worktree even when
    /// `folder` is a subfolder of it, in git's order. Every other refusal is Git: an empty or NUL-holding folder path
    /// or a folder that is not there (git does not run), and git's own failure, an unmerged path that is not UTF-8
    /// among them; a failed git's args name the folder (in_folder).
    pub fn index_tree(&self, folder: &Path) -> Result<Oid, IndexTreeError> {
        usable_worktree_path(folder).map_err(IndexTreeError::Git)?;
        index_tree_from_outcome(
            in_folder(folder, || GitVcs::default().index_as_tree(folder)).map_err(IndexTreeError::Git)?,
        )
    }
}
