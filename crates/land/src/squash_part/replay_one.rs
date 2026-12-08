//! replay_one: one zone commit replayed alone onto a new parent, by id, moving no ref.
//! No unit test: it only calls join's replay_mapped_by_id. Covered by tests/squash_part_zit/reorder_cases.rs through
//! squash_part_with_commit_hooks.

use gitio::{Git, Oid};
use join::{replay_mapped_by_id, JoinError, MappedReplay};

/// The replay of `parent..commit` onto `onto` by join's replay_mapped_by_id: no ref is read or made for `commit`, and
/// a commit emptied on `onto` is dropped and mapped to `onto`. Writes objects; moves no ref.
pub(super) fn replay_one(git: &Git, parent: &Oid, commit: &Oid, onto: &Oid) -> Result<MappedReplay, JoinError> {
    replay_mapped_by_id(git, parent, commit, onto)
}
