//! drop_op: the oplog op that creates a drop's kept refs and deletes the request branch and its snapshot ref.

use gitio::{GitError, Oid};
use oplog::{Op, RefMove};

/// Kind "folder-drop", key "folders:drop:<branch_ref>@<tip hex>:<op_id>", reason "drop folder branch <branch_ref>".
/// Its moves, in order: each of `kept` created at its commit (old None: the ref must not exist), then `branch_ref`
/// deleted from `tip`, then, when `snap` is Some((ref, oid)), that snapshot ref deleted from its oid. A deletion's new
/// is all zeros the length of `tip` (oplog RefMove). The kept refs carry `op_id`, so the key does too: each drop is
/// its own op. The caller supplies `op_id` and `at` (unix seconds), so this stays pure. The Err is Oid::parse's
/// refusal of the zeros, which zeros of an Oid's own length (40 or 64) never get.
pub(crate) fn drop_op(
    op_id: String,
    actor: String,
    at: u64,
    branch_ref: &str,
    tip: &Oid,
    snap: Option<(&str, &Oid)>,
    kept: &[(String, Oid)],
) -> Result<Op, GitError> {
    let zero = Oid::parse(&"0".repeat(tip.as_str().len()))?;
    let created = kept.iter().map(|(refname, oid)| RefMove {
        refname: refname.clone(),
        old: None,
        new: oid.clone(),
    });
    let deleted = std::iter::once((branch_ref, tip)).chain(snap).map(|(refname, oid)| RefMove {
        refname: refname.to_string(),
        old: Some(oid.clone()),
        new: zero.clone(),
    });
    Ok(Op {
        key: format!("folders:drop:{branch_ref}@{}:{op_id}", tip.as_str()),
        op_id,
        kind: "folder-drop".to_string(),
        actor,
        reason: format!("drop folder branch {branch_ref}"),
        at,
        moves: created.chain(deleted).collect(),
    })
}
