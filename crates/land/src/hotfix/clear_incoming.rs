use super::incoming_cleared_op;
use crate::landing::PublishError;
use gitio::{Git, Oid};
use oplog::{apply, new_op_id, unix_now, ChangeId};
use std::path::Path;

pub(crate) fn clear_incoming(
    origin: &Git,
    common: &Path,
    hotfix: &Oid,
    change_id: &ChangeId,
    actor: &str,
) -> Result<(), PublishError> {
    let listed = origin.list_refs(&format!("refs/wuji/incoming/{hotfix}/")).map_err(PublishError::Git)?;
    if !listed.is_empty() {
        let op = incoming_cleared_op(hotfix, listed, change_id, actor, new_op_id(), unix_now());
        apply(origin, common, &op).map_err(PublishError::Oplog)?;
    }
    Ok(())
}
