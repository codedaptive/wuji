use crate::oid_from_revision::oid_from_revision;
use crate::peeled_tree::peeled_tree;
use crate::Git;
use ccvcslib::{GitVcs, Revision, Vcs};
use wuji_types::{GitError, Oid};

pub(crate) fn git_tree_of(git: &Git, commit: &Oid) -> Result<Oid, GitError> {
    let vcs = GitVcs::default();
    let rev = Revision(commit.as_str().to_string());
    oid_from_revision(peeled_tree(vcs.tree_with_paths(&git.repo, &rev, &rev, &[]))?)
}
