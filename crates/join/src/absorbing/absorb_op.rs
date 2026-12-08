//! absorb_op: the op that moves a request ref to its rewritten tip. absorb_op_tests covers every field.

use gitio::Oid;
use oplog::{Op, RefMove};

/// Kind `absorb`, one move of `request_ref` from `from` (T) to `to` (the new tip). The key is
/// `absorb:<request_ref>:<from>:<to>`, as the spec names it. The reason names the ref and both ids.
pub(crate) fn absorb_op(request_ref: &str, from: &Oid, to: &Oid, op_id: String, actor: &str, at: u64) -> Op {
    Op {
        op_id,
        key: format!("absorb:{request_ref}:{from}:{to}"),
        kind: "absorb".to_string(),
        actor: actor.to_string(),
        reason: format!("absorb moves {request_ref} from {from} to {to}"),
        at,
        moves: vec![RefMove { refname: request_ref.to_string(), old: Some(from.clone()), new: to.clone() }],
    }
}
