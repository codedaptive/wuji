use gitio::Oid;
use oplog::{ChangeId, Op, RefMove};

pub(crate) fn incoming_cleared_op(
    hotfix: &Oid,
    listed: Vec<(Oid, String)>,
    change_id: &ChangeId,
    actor: &str,
    op_id: String,
    at: u64,
) -> Op {
    let prefix = format!("refs/wuji/incoming/{hotfix}/");
    let Ok(zero) = Oid::parse(&"0".repeat(hotfix.as_str().len())) else {
        unreachable!("zero hex digits at a validated Oid width form a valid Oid");
    };
    Op {
        key: format!("incoming-cleared:{prefix}:{op_id}"),
        op_id,
        kind: "incoming-cleared".into(),
        actor: actor.into(),
        reason: format!("incoming-cleared {change_id} deletes {prefix}"),
        at,
        moves: listed
            .into_iter()
            .map(|(oid, refname)| RefMove { refname, old: Some(oid), new: zero.clone() })
            .collect(),
    }
}
