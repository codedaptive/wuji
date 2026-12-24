use wuji_types::{Oid, Op, RefMove};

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
