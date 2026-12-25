use wuji_types::{SnapshotError, SnapshotTarget};
use wuji_types::Oid;
use wuji_types::{ChangeId, WujiTrailers};

pub(crate) fn save_change_id(
    head: &Oid,
    head_trailers: &WujiTrailers,
    target: &SnapshotTarget,
) -> Result<Option<ChangeId>, SnapshotError> {
    let ours = head_trailers.request.as_deref() == Some(target.request.as_str())
        && head_trailers.zone.as_deref() == Some(target.zone.as_str());
    match (&head_trailers.change_id, ours) {
        (_, false) => Ok(None),
        (Some(id), true) => Ok(Some(id.clone())),
        (None, true) => Err(SnapshotError::ChangeIdMissing { head: head.clone() }),
    }
}
