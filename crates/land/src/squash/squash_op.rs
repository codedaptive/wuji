use gitio::Oid;
use oplog::{Op, RefMove};

pub(crate) fn squash_op(
    kind: &str,
    squash_ref: &str,
    old: Option<&Oid>,
    new: &Oid,
    op_id: String,
    actor: &str,
    at: u64,
) -> Op {
    let old_key = old.map_or("none", Oid::as_str);
    let old_reason = old.map_or("nothing", Oid::as_str);
    let moved = if kind == "land-squash-request" { "request squash" } else { "squash" };
    Op {
        key: format!("{kind}:{squash_ref}:{old_key}:{new}:{op_id}"),
        op_id,
        kind: kind.to_string(),
        actor: actor.to_string(),
        reason: format!("{moved} moves {squash_ref} from {old_reason} to {new}"),
        at,
        moves: vec![RefMove { refname: squash_ref.to_string(), old: old.cloned(), new: new.clone() }],
    }
}
