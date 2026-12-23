use wuji_types::Oid;
use wuji_types::{Op, RefMove};

pub(crate) fn save_op(branch: &str, head: &Oid, commit: &Oid, actor: &str, op_id: String, at: u64) -> Op {
    Op {
        key: format!("save {branch} {op_id}"),
        op_id,
        kind: "save".to_string(),
        actor: actor.to_string(),
        reason: "save".to_string(),
        at,
        moves: vec![RefMove { refname: branch.to_string(), old: Some(head.clone()), new: commit.clone() }],
    }
}
