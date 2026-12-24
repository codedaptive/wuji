use wuji_types::{ChangeId, Oid, Op, RefMove};

#[allow(clippy::too_many_arguments)]
pub(crate) fn integration_op(
    kind: &str,
    refname: &str,
    old: &Oid,
    new: &Oid,
    change_id: &ChangeId,
    op_id: String,
    actor: &str,
    at: u64,
) -> Op {
    Op {
        key: format!("{kind}:{refname}:{old}:{new}:{op_id}"),
        op_id,
        kind: kind.to_string(),
        actor: actor.to_string(),
        reason: format!("{kind} {change_id} moves {refname} from {old} to {new}"),
        at,
        moves: vec![RefMove { refname: refname.to_string(), old: Some(old.clone()), new: new.clone() }],
    }
}
