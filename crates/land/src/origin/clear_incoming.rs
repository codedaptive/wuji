use super::incoming_cleared_op;
use crate::landing::PublishError;
use wuji_api::{GitRefs, LogOps};
use wuji_types::{ChangeId, Oid};

pub(crate) fn clear_incoming<G: ?Sized + GitRefs, L: ?Sized + LogOps>(
    origin_git: &G,
    origin_log: &L,
    hotfix: &Oid,
    change_id: &ChangeId,
    actor: &str,
) -> Result<(), PublishError> {
    let listed = origin_git.list_refs(&format!("refs/wuji/incoming/{hotfix}/")).map_err(PublishError::Git)?;
    if !listed.is_empty() {
        let op = incoming_cleared_op(hotfix, listed, change_id, actor, origin_log.new_op_id(), origin_log.unix_now());
        origin_log.apply(&op).map_err(PublishError::Oplog)?;
    }
    Ok(())
}
