//! resolved_commit_of: the resolved commit, for a caller continuing a paused mapped replay itself.
//! No unit test: it only joins resolved_commit_of_in to gitio::Git; resolved_commit_of_in_tests cover the rule and
//! tests/replay_mapped/continued.rs's resolved_commit_finishes_continued_mapped_replay_cleanly covers it.

use crate::resolved_commit_of_in::resolved_commit_of_in;
use crate::JoinError;
use gitio::{Git, Oid};

/// Writes a commit of `resolved_tree` on `replayed_tip` with the conflicted `commit`'s message and author, as
/// resolve does; a `commit` with an empty author date is refused before any commit is written.
pub fn resolved_commit_of(git: &Git, commit: &Oid, replayed_tip: &Oid, resolved_tree: &Oid) -> Result<Oid, JoinError> {
    resolved_commit_of_in(git, commit, replayed_tip, resolved_tree)
}
