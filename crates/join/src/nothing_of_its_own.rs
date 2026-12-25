use wuji_api::{GitHistory, GitObjects};
use wuji_types::{JoinRunError, Oid};

pub(crate) fn nothing_of_its_own<G: ?Sized + GitObjects + GitHistory>(
    git: &G,
    base: &Oid,
    tip: &Oid,
) -> Result<bool, JoinRunError> {
    let tip_tree = git.commit_info(tip).map_err(JoinRunError::Git)?.tree;
    let base_tree = git.commit_info(base).map_err(JoinRunError::Git)?.tree;
    Ok(tip_tree == base_tree && !git.rev_list(base, tip).map_err(JoinRunError::Git)?.is_empty())
}
