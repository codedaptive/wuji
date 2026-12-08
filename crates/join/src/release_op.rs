//! release_op: the op that moves a request ref off its partners. release_op_tests covers every field.

use crate::rebase_op::rebase_op;
use gitio::Oid;
use oplog::Op;

/// rebase_op's op (kind `join-rebase`, its key, one move of `request_ref` from `from` to `to`), since a release is a
/// rebase of the request and is finished and undone as one; only the reason differs, naming the release.
pub(crate) fn release_op(
    request_ref: &str,
    from: &Oid,
    to: &Oid,
    onto: &Oid,
    op_id: String,
    actor: &str,
    at: u64,
) -> Op {
    Op {
        reason: format!("release takes {request_ref} off its partners: from {from} to {to}, replayed onto {onto}"),
        ..rebase_op(request_ref, from, to, onto, op_id, actor, at)
    }
}
