use wuji_types::Oid;
use wuji_types::{Op, RefMove};

pub(crate) fn snapshot_op(
    refname: &str,
    previous: Option<&Oid>,
    commit: &Oid,
    actor: &str,
    op_id: String,
    at: u64,
) -> Op {
    Op {
        key: format!("snapshot {refname} {op_id}"),
        op_id,
        kind: "snapshot".to_string(),
        actor: actor.to_string(),
        reason: "snapshot".to_string(),
        at,
        moves: vec![RefMove { refname: refname.to_string(), old: previous.cloned(), new: commit.clone() }],
    }
}
