use wuji_api::GitObjects;
use wuji_types::{CommitInfo, JoinError, Oid};

pub(crate) fn replay_parent<'a, G: ?Sized + GitObjects>(
    git: &G,
    commit: &Oid,
    info: &'a CommitInfo,
) -> Result<&'a Oid, JoinError> {
    match info.parents.as_slice() {
        [parent] => Ok(parent),
        [] => Err(JoinError::RootCommit(commit.clone())),
        [first, ..] if git.commit_info(first)?.tree == info.tree => Ok(first),
        _ => Err(JoinError::MergeCommit(commit.clone())),
    }
}
