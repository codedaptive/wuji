use crate::landing::publish_push_key;
use crate::squash::LandRefs;
use wuji_types::{ChangeId, Oid, Op, RefMove};

const KIND: &str = "publish-push";

pub(crate) fn publish_push_op(
    refs: &LandRefs,
    old: Option<&Oid>,
    new: &Oid,
    change_id: &ChangeId,
    op_id: String,
    actor: &str,
    at: u64,
) -> Op {
    let refname = format!("refs/heads/{}", refs.origin_branch);
    let from = old.map_or_else(|| "absent".to_string(), Oid::to_string);
    Op {
        key: publish_push_key(refs, old, new),
        op_id,
        kind: KIND.to_string(),
        actor: actor.to_string(),
        reason: format!("{KIND} {change_id} moves {refname} from {from} to {new}"),
        at,
        moves: vec![RefMove { refname, old: old.cloned(), new: new.clone() }],
    }
}
