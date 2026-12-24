use wuji_types::{GitError, Oid, Op, RefMove};

pub(crate) fn withdraw_op(squash_ref: &str, old: &Oid, op_id: String, actor: &str, at: u64) -> Result<Op, GitError> {
    let zero = Oid::parse(&"0".repeat(old.as_str().len()))?;
    Ok(Op {
        key: format!("land-withdraw:{squash_ref}:{old}:{op_id}"),
        op_id,
        kind: "land-withdraw".to_string(),
        actor: actor.to_string(),
        reason: format!("withdraw deletes {squash_ref} at {old}"),
        at,
        moves: vec![RefMove { refname: squash_ref.to_string(), old: Some(old.clone()), new: zero }],
    })
}
