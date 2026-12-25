use crate::save_change_id::save_change_id;
use wuji_api::{GitObjects, LogOps};
use wuji_types::{pick_wuji_trailers, ChangeId, Oid, SnapshotError, SnapshotTarget, WujiTrailerError};

pub(crate) fn save_change_id_for<G, L>(
    git: &G,
    log: &L,
    target: &SnapshotTarget,
    head: &Oid,
    message: &str,
) -> Result<Option<ChangeId>, SnapshotError>
where
    G: GitObjects + ?Sized,
    L: LogOps + ?Sized,
{
    let SnapshotTarget::Request { zone, request, .. } = target else {
        return Ok(None);
    };
    let trailers = git
        .trailers(message)
        .map_err(WujiTrailerError::Git)
        .and_then(|pairs| pick_wuji_trailers(&pairs).map_err(WujiTrailerError::ChangeId))
        .map_err(SnapshotError::Trailers)?;
    match save_change_id(head, &trailers, zone, request)? {
        Some(id) => Ok(Some(id)),
        None => log.new_change_id().map(Some).map_err(SnapshotError::ChangeId),
    }
}
