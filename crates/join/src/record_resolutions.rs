//! record_resolutions: a resolve's resolutions recorded in the remembered-resolutions store (SPEC-join WO-join-5).
//! resolve_on_base calls it through record_and_pause and record_and_finish after its continued replay, once the round
//! is accepted: paused again, before writing the new pause; clean, once the folder tree is built and before the final
//! op. A resolve refused before that point records nothing; a refusal after it leaves the entries (a repeat records
//! them again, but after a refused final op it finishes from the saved state without recording).
//! No unit test: it writes the store's real files. The integration tests in tests/resolution/remembered.rs cover it:
//! the entry written for the same three blobs, nothing for a path added on both sides or for a resolution that
//! deletes the path.

use crate::join_state::JoinState;
use crate::replay_git::ReplayGit;
use crate::resolution_key_at::resolution_key_at;
use crate::write_resolution::write_resolution;
use crate::{JoinError, JoinRunError};
use gitio::{GitError, Oid, TreeEntryError};
use std::path::PathBuf;

/// Records, for each of `state.files`, the blob at the path in `resolved_tree` under the key of the blobs there in
/// the paused commit's parent, the replayed tip and the commit (the three sides replay keyed the conflict on). A path
/// with no key (a side has no blob there), or that `resolved_tree` lacks (the resolution deleted it) or holds as no
/// blob, records nothing. A commit without exactly one parent records nothing: replay keys only on one-parent
/// commits, refusing root and merge commits before any merge, so a paused commit has one parent. The common dir is
/// asked once, at the first record. A git failure is Replay(Git); a store write failure is write_resolution's
/// StateWrite.
pub(crate) fn record_resolutions(
    git: &impl ReplayGit,
    state: &JoinState,
    resolved_tree: &Oid,
) -> Result<(), JoinRunError> {
    let info = git.commit_info(&state.commit).map_err(replay_error)?;
    let [parent] = info.parents.as_slice() else {
        return Ok(());
    };
    let mut common: Option<PathBuf> = None;
    for path in &state.files {
        let Some(key) = resolution_key_at(git, parent, &state.replayed_tip, &state.commit, path).map_err(replay_error)?
        else {
            continue;
        };
        let resolved = match git.tree_entry_typed(resolved_tree, path) {
            Ok(Some(blob)) => blob,
            Ok(None) | Err(TreeEntryError::NotABlob { .. }) => continue,
            Err(TreeEntryError::Git(error)) => return Err(replay_error(error)),
        };
        let common = match &mut common {
            Some(dir) => dir,
            None => common.insert(git.common_dir().map_err(replay_error)?),
        };
        write_resolution(common, &key, &resolved)?;
    }
    Ok(())
}

/// A git failure while recording, mapped as continue_replay maps every failure past the resolved tree.
fn replay_error(error: GitError) -> JoinRunError {
    JoinRunError::Replay(JoinError::Git(error))
}
