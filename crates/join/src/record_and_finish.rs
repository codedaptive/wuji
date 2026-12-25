use wuji_api::{FileSystem, GitRepo, GitObjects, LogOps};
use crate::finish_resolve::finish_resolve;
use crate::join_state::JoinState;
use crate::record_resolutions::record_resolutions;
use crate::resolved_folder_tree::resolved_folder_tree;
use crate::save_join_state::save_join_state;
use crate::state_base_after::state_base_after;
use crate::{JoinAnswer, RequestBase};
use wuji_types::{JoinRunError, Oid};
use std::path::Path;

#[allow(clippy::too_many_arguments)]
pub(crate) fn record_and_finish<G: ?Sized + GitRepo + GitObjects, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    git_dir: &Path,
    path: &Path,
    mut state: JoinState,
    tree: &Oid,
    resolved_tree: &Oid,
    from: Oid,
    to: Oid,
    actor: &str,
) -> Result<(JoinAnswer, Option<RequestBase>), JoinRunError> {
    let folder_tree = resolved_folder_tree(git, &state, tree)?;
    record_resolutions(git, fs, git_dir, &mut state, resolved_tree)?;
    state.rebased_to = Some(to.clone());
    state.folder_tree = Some(folder_tree.clone());
    save_join_state(fs, git_dir, &state)?;
    finish_resolve(log, fs, path, &state, from, to, Some(folder_tree), actor)
        .map(|answer| (answer, Some(state_base_after(&state))))
}
