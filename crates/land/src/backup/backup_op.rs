use super::{push_ref_moves, BackupError};
use wuji_types::{Op, PushRef};

pub(crate) fn backup_op(
    host: &str,
    op_id: String,
    actor: &str,
    at: u64,
    pushes: &[PushRef],
) -> Result<Op, BackupError> {
    Ok(Op {
        key: format!("land-backup:{host}:{op_id}"),
        op_id,
        kind: "land-backup".to_string(),
        actor: actor.to_string(),
        reason: format!("backup pushes in-flight refs to refs/wuji-backup/{host}/ on the remote"),
        at,
        moves: push_ref_moves(pushes).map_err(BackupError::Git)?,
    })
}
