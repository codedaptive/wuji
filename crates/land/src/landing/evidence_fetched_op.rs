use gitio::Oid;
use oplog::{ChangeId, Op, RefMove};

pub(crate) fn evidence_fetched_op(
    refname: String,
    record: Oid,
    change_id: &ChangeId,
    actor: &str,
    op_id: String,
    at: u64,
) -> Op {
    Op {
        op_id,
        key: format!("evidence-fetched:{refname}:{record}"),
        kind: "evidence-fetched".into(),
        actor: actor.into(),
        reason: format!("evidence-fetched {change_id} creates {refname} at {record}"),
        at,
        moves: vec![RefMove { refname, old: None, new: record }],
    }
}
