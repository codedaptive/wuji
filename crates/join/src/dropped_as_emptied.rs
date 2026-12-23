use wuji_api::GitObjects;
use wuji_types::{GitError, Oid};

pub(crate) fn dropped_as_emptied<G: ?Sized + GitObjects>(
    git: &G,
    running_tip: &Oid,
    tree: &Oid,
    parent: &Oid,
    source_tree: &Oid,
) -> Result<bool, GitError> {
    Ok(git.commit_info(running_tip)?.tree == *tree && git.commit_info(parent)?.tree != *source_tree)
}
