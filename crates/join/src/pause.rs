use wuji_api::{FileSystem, GitRepo};
use crate::join_state::JoinState;
use crate::save_join_state::save_join_state;
use wuji_types::{JoinAnswer, JoinRunError, Oid};
use std::path::Path;

pub(crate) fn pause<G: ?Sized + GitRepo>(
    git: &G,
    fs: &dyn FileSystem,
    folder: &Path,
    state: JoinState,
    not_replayed: Vec<Oid>,
) -> Result<JoinAnswer, JoinRunError> {
    let git_dir = git.git_dir(folder).map_err(JoinRunError::Git)?;
    let path = save_join_state(fs, &git_dir, &state)?;
    Ok(JoinAnswer::Conflicted { commit: state.commit, files: state.files, state: path, not_replayed })
}
