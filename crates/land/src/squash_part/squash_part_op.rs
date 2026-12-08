//! squash_part_op: the op that moves a zone's squash ref and its branch together, with the replay records of a new
//! order. squash_part_op_tests covers it.

use gitio::Oid;
use oplog::{Op, RefMove};

/// Kind `land-squash-part`: the `squash` move, then the `zone` move, then the `records` moves, so one op moves all
/// of them. The key is `land-squash-part:<squash ref>:<old or none>:<new>:<zone old or none>:<zone new>:<op_id>`: it
/// carries the op id so each attempt is its own op, as squash_op's key does, because a done record of an earlier
/// move (one later undone, say) must never answer this one. The reason names both refs.
pub(crate) fn squash_part_op(
    squash: &RefMove,
    zone: &RefMove,
    records: Vec<RefMove>,
    op_id: String,
    actor: &str,
    at: u64,
) -> Op {
    let old = |m: &RefMove| m.old.as_ref().map_or("none", Oid::as_str).to_string();
    Op {
        // Before op_id, which the next field moves.
        key: format!(
            "land-squash-part:{}:{}:{}:{}:{}:{op_id}",
            squash.refname,
            old(squash),
            squash.new,
            old(zone),
            zone.new
        ),
        op_id,
        kind: "land-squash-part".to_string(),
        actor: actor.to_string(),
        reason: format!(
            "squash part moves {} to {} and {} from {} to {}",
            squash.refname,
            squash.new,
            zone.refname,
            old(zone),
            zone.new
        ),
        at,
        moves: [squash.clone(), zone.clone()].into_iter().chain(records).collect(),
    }
}
