use wuji_api::{FileSystem, GitRepo, GitObjects};
use crate::add_resolution_pair::add_resolution_pair;
use crate::join_state::JoinState;
use crate::read_resolution::read_resolution;
use crate::resolution_key_at::resolution_key_at;
use crate::save_join_state::save_join_state;
use crate::write_resolution::write_resolution;
use crate::{JoinError, JoinRunError};
use wuji_types::{GitError, Oid, TreeEntryError};
use std::path::Path;

pub(crate) fn record_resolutions<G: ?Sized + GitRepo + GitObjects>(
    git: &G,
    fs: &dyn FileSystem,
    git_dir: &Path,
    state: &mut JoinState,
    resolved_tree: &Oid,
) -> Result<(), JoinRunError> {
    let entries = resolution_entries(git, state, resolved_tree)?;
    if entries.is_empty() {
        return Ok(());
    }
    let common = git.common_dir().map_err(replay_error)?;
    for (key, blob) in &entries {
        add_resolution_pair(&mut state.resolutions, key, blob, || read_resolution(fs, &common, key));
    }
    save_join_state(fs, git_dir, state)?;
    entries.iter().try_for_each(|(key, blob)| write_resolution(fs, &common, key, blob))
}

fn resolution_entries<G: ?Sized + GitObjects>(
    git: &G,
    state: &JoinState,
    resolved_tree: &Oid,
) -> Result<Vec<(String, Oid)>, JoinRunError> {
    let info = git.commit_info(&state.commit).map_err(replay_error)?;
    let [parent] = info.parents.as_slice() else {
        return Ok(Vec::new());
    };
    let mut entries = Vec::new();
    for path in &state.files {
        let Some(key) = resolution_key_at(git, parent, &state.replayed_tip, &state.commit, path).map_err(replay_error)?
        else {
            continue;
        };
        match git.tree_entry_typed(resolved_tree, path) {
            Ok(Some(blob)) => entries.push((key, blob)),
            Ok(None) | Err(TreeEntryError::NotABlob { .. }) => {}
            Err(TreeEntryError::Git(error)) => return Err(replay_error(error)),
        }
    }
    Ok(entries)
}

fn replay_error(error: GitError) -> JoinRunError {
    JoinRunError::Replay(JoinError::Git(error))
}
