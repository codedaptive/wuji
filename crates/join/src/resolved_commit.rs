use wuji_api::GitObjects;
use crate::join_state::JoinState;
use crate::resolved_commit_of_in::resolved_commit_of_in;
use crate::JoinError;
use wuji_types::Oid;

pub(crate) fn resolved_commit<G: ?Sized + GitObjects>(
    git: &G,
    state: &JoinState,
    resolved_tree: &Oid,
) -> Result<Oid, JoinError> {
    resolved_commit_of_in(git, &state.commit, &state.replayed_tip, resolved_tree)
}
