use crate::{Op, OpCaller, RefMove};

pub fn caller_op(caller: &OpCaller, kind: &str, op_id: String, at: u64, moves: Vec<RefMove>) -> Op {
    Op {
        op_id,
        key: caller.key.clone(),
        kind: kind.to_string(),
        actor: caller.actor.clone(),
        reason: caller.reason.clone(),
        at,
        moves,
    }
}
