//! record_resolutions: a resolve's resolutions recorded in the remembered-resolutions store (SPEC-join WO-join-5).
//! resolve_on_base calls it through record_and_pause and record_and_finish after its continued replay, once the round
//! is accepted: paused again, before writing the new pause; clean, once the folder tree is built and before the final
//! op. It saves the round's pairs in the state it resolves from before it writes the store, so a repeat or a kill
//! after that save goes by the saved list and every key keeps its first before.
//! No unit test: it writes the store's and the state's real files; add_resolution_pair_tests covers the list. The
//! integration tests in tests/resolution cover it: remembered.rs the entry written for the same three blobs, nothing
//! for a path added on both sides or for a resolution that deletes the path; put_back.rs the pairs of each round and
//! their befores across a repeat.

use crate::add_resolution_pair::add_resolution_pair;
use crate::join_state::JoinState;
use crate::read_resolution::read_resolution;
use crate::replay_git::ReplayGit;
use crate::resolution_key_at::resolution_key_at;
use crate::save_join_state::save_join_state;
use crate::write_resolution::write_resolution;
use crate::{JoinError, JoinRunError};
use gitio::{GitError, Oid, TreeEntryError};
use std::path::Path;

/// Records, for each of `state.files`, the blob at the path in `resolved_tree` under the key of the blobs there in
/// the paused commit's parent, the replayed tip and the commit (the three sides replay keyed the conflict on). A path
/// with no key (a side has no blob there), or that `resolved_tree` lacks (the resolution deleted it) or holds as no
/// blob, records nothing. A commit without exactly one parent records nothing: replay keys only on one-parent
/// commits, refusing root and merge commits before any merge, so a paused commit has one parent.
/// With nothing to record it saves and writes nothing. Otherwise, before any store write, it adds each entry to
/// `state.resolutions` (add_resolution_pair, the before read from the store) and saves `state` in `git_dir`
/// (save_join_state); then it writes each entry. A git failure is Replay(Git); a save failure is save_join_state's;
/// a store write failure is write_resolution's StateWrite.
pub(crate) fn record_resolutions(
    git: &impl ReplayGit,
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
        add_resolution_pair(&mut state.resolutions, key, blob, || read_resolution(&common, key));
    }
    save_join_state(git_dir, state)?;
    entries.iter().try_for_each(|(key, blob)| write_resolution(&common, key, blob))
}

/// Each conflicted path's store key and resolved blob, in the order of `state.files`, skipping the paths
/// record_resolutions records nothing for.
fn resolution_entries(
    git: &impl ReplayGit,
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

/// A git failure while recording, mapped as continue_replay maps every failure past the resolved tree.
fn replay_error(error: GitError) -> JoinRunError {
    JoinRunError::Replay(JoinError::Git(error))
}
