//! The oplog op that moves a folder's branch from the move's old tip to its new tip.

use wuji_types::{Oid, Op, RefMove};

pub fn move_op(op_id: String, actor: String, at: u64, branch_ref: &str, old: &Oid, new: &Oid) -> Op {
    Op {
        op_id,
        key: format!("folders:move:{branch_ref}@{}..{}", old.as_str(), new.as_str()),
        kind: "folder-move".to_string(),
        actor,
        reason: format!("move folder branch {branch_ref} to {}", new.as_str()),
        at,
        moves: vec![RefMove {
            refname: branch_ref.to_string(),
            old: Some(old.clone()),
            new: new.clone(),
        }],
    }
}
