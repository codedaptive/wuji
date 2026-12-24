use super::push_ref_moves;
use wuji_types::{GitError, Op, PushRef};

pub(crate) fn checkpoint_op(
    refname: &str,
    op_id: String,
    actor: &str,
    at: u64,
    pushes: &[PushRef],
) -> Result<Op, GitError> {
    Ok(Op {
        key: format!("save-push:{refname}:{op_id}"),
        op_id,
        kind: "save-push".into(),
        actor: actor.into(),
        reason: format!("save-push puts {refname} on the remote"),
        at,
        moves: push_ref_moves(pushes)?,
    })
}
