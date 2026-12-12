use gitio::Oid;
use oplog::{new_op_id, unix_now, Op, RefMove};

pub(super) fn promote_op(remote: Option<&str>, refname: &str, old: Option<&Oid>, new: &Oid, actor: &str) -> Op {
    let op_id = new_op_id();
    let from = old.map_or_else(|| "absent".to_string(), Oid::to_string);
    let (kind, prefix) = match remote {
        Some(name) => ("promote-push", format!("promote-push:{name}")),
        None => ("promote", "promote".to_string()),
    };
    Op {
        key: format!("{prefix}:{refname}:{from}:{new}:{op_id}"),
        op_id,
        kind: kind.into(),
        actor: actor.into(),
        reason: format!("{kind} moves {refname} from {from} to {new}"),
        at: unix_now(),
        moves: vec![RefMove { refname: refname.into(), old: old.cloned(), new: new.clone() }],
    }
}
