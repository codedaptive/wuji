//! squash_part_refs_joined: the refs a land-squash-part op moves, as one line of text. Pure;
//! squash_part_refs_joined_tests.

use oplog::OpRecord;

/// The refnames of the op's first two moves (a land-squash-part op moves the squash ref then the zone branch),
/// joined by `joiner`.
pub fn squash_part_refs_joined(record: &OpRecord, joiner: &str) -> String {
    record.moves.iter().take(2).map(|m| m.refname.as_str()).collect::<Vec<_>>().join(joiner)
}
