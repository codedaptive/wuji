use wuji_types::{Oid, Op, RefMove};

pub(crate) fn zone_move_op(
    zone_ref: &str,
    old: &Oid,
    new: &Oid,
    records: Vec<RefMove>,
    op_id: String,
    actor: &str,
    at: u64,
) -> Op {
    Op {
        key: format!("after-publish:{zone_ref}:{old}:{new}:{op_id}"),
        op_id,
        kind: "after-publish".to_string(),
        actor: actor.to_string(),
        reason: format!("after-publish moves {zone_ref} from {old} to {new}"),
        at,
        moves: std::iter::once(RefMove { refname: zone_ref.to_string(), old: Some(old.clone()), new: new.clone() })
            .chain(records)
            .collect(),
    }
}
