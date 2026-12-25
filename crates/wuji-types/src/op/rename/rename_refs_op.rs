use super::{RENAME_REFS_KIND, RENAME_REFS_REASON};
use crate::{Op, RefMove};

pub fn rename_refs_op(moves: Vec<RefMove>, op_id: String, at: u64, actor: &str) -> Op {
    let olds: Vec<String> = moves
        .iter()
        .filter_map(|m| m.old.as_ref().map(|oid| format!("{}={}", m.refname, oid.as_str())))
        .collect();
    Op {
        op_id,
        key: format!("rename-refs:{}", olds.join(",")),
        kind: RENAME_REFS_KIND.to_string(),
        actor: actor.to_string(),
        reason: RENAME_REFS_REASON.to_string(),
        at,
        moves,
    }
}
