//! The oplog op that makes a folder's branch at a commit.

use wuji_types::{Oid, Op, RefMove};

pub fn branch_op(op_id: String, actor: String, at: u64, branch: &str, commit: &Oid) -> Op {
    Op {
        op_id,
        key: format!("folders:branch:{branch}@{}", commit.as_str()),
        kind: "folder-branch".to_string(),
        actor,
        reason: format!("make folder branch {branch}"),
        at,
        moves: vec![RefMove {
            refname: format!("refs/heads/{branch}"),
            old: None,
            new: commit.clone(),
        }],
    }
}
