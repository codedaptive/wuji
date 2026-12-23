use wuji_api::GitObjects;
use crate::join_state::JoinState;
use crate::tree_refusal::tree_refusal;
use crate::JoinRunError;
use wuji_types::Oid;

pub(crate) fn resolved_folder_tree<G: ?Sized + GitObjects>(
    git: &G,
    state: &JoinState,
    caller_tree: &Oid,
) -> Result<Oid, JoinRunError> {
    let info = git.commit_info(&state.request_tip).map_err(JoinRunError::Git)?;
    git.tree_with_paths_answered(&info.tree, caller_tree, &state.all_files)
        .map_err(|error| tree_refusal(error, &state.all_files))
}
