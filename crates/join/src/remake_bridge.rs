use wuji_api::GitObjects;
use wuji_types::{CommitInfo, JoinError, Oid};

pub(crate) fn remake_bridge<G: ?Sized + GitObjects>(
    git: &G,
    running_tip: &Oid,
    info: &CommitInfo,
) -> Result<Oid, JoinError> {
    let mut parents = info.parents.clone();
    parents[0] = running_tip.clone();
    Ok(git.commit_tree(&git.commit_info(running_tip)?.tree, &parents, &info.message, Some(&info.author), None)?)
}
