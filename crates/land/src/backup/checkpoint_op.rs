use super::push_ref_moves;
use wuji_types::{GitError, Op, PushRef};

pub(crate) fn checkpoint_op(
    kind: &str,
    refname: &str,
    op_id: String,
    actor: &str,
    at: u64,
    pushes: &[PushRef],
) -> Result<Op, GitError> {
    Ok(Op {
        key: format!("{kind}:{refname}:{op_id}"),
        op_id,
        kind: kind.into(),
        actor: actor.into(),
        reason: format!("{kind} puts {refname} on the remote"),
        at,
        moves: push_ref_moves(pushes)?,
    })
}
