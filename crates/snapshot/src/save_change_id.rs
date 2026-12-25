use wuji_types::{ChangeId, Oid, SnapshotError, WujiTrailers};

pub(crate) fn save_change_id(
    head: &Oid,
    head_trailers: &WujiTrailers,
    zone: &str,
    request: &str,
) -> Result<Option<ChangeId>, SnapshotError> {
    let ours = head_trailers.request.as_deref() == Some(request) && head_trailers.zone.as_deref() == Some(zone);
    match (&head_trailers.change_id, ours) {
        (_, false) => Ok(None),
        (Some(id), true) => Ok(Some(id.clone())),
        (None, true) => Err(SnapshotError::ChangeIdMissing { head: head.clone() }),
    }
}
