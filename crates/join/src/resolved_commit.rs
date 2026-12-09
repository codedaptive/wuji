//! resolved_commit: the commit a resolve makes from the resolved tree.
//! No unit test: it only passes the paused state's fields to resolved_commit_of_in; resolved_commit_of_in_tests cover
//! the rule and the resolution ZITs cover it through resolve.

use crate::join_state::JoinState;
use crate::replay_git::ReplayGit;
use crate::resolved_commit_of_in::resolved_commit_of_in;
use crate::JoinError;
use gitio::Oid;

/// Writes the resolved commit of `resolved_tree` (built by continue_replay) for the paused state: on its replayed tip,
/// with its conflicted commit's message and author, by resolved_commit_of_in's rule.
pub(crate) fn resolved_commit(
    git: &impl ReplayGit,
    state: &JoinState,
    resolved_tree: &Oid,
) -> Result<Oid, JoinError> {
    resolved_commit_of_in(git, &state.commit, &state.replayed_tip, resolved_tree)
}
