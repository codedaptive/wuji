//! Git::tree_of: the tree a commit or other tree-ish id names. It asks ccvcslib's question 59 (`tree_with_paths`)
//! in the repository with no paths, read by peeled_tree, and converts the tree id with oid_from_revision.

use crate::oid_from_revision::oid_from_revision;
use crate::peeled_tree::peeled_tree;
use crate::Git;
use ccvcslib::{GitVcs, Revision, Vcs};
use wuji_types::{GitError, Oid};

impl Git {
    /// The tree id of `commit`. A commit, an annotated tag or a tree id each answer its tree (any tree-ish git's
    /// read-tree takes); a blob id or an unknown id is git's read-tree failure, a GitError. It reads only the tree,
    /// never the commit's message, author or committer, so unlike commit_info a commit whose author, committer or
    /// message is not UTF-8 still answers its tree.
    pub fn tree_of(&self, commit: &Oid) -> Result<Oid, GitError> {
        let vcs = GitVcs::default();
        let rev = Revision(commit.as_str().to_string());
        oid_from_revision(peeled_tree(vcs.tree_with_paths(&self.repo, &rev, &rev, &[]))?)
    }
}
