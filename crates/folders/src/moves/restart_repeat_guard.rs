use gitio::Oid;
use oplog::OpRecord;

use super::restart_repeat_key::restart_repeat_key;
use super::RestartZone;
use crate::FolderRecord;

pub(super) fn restart_repeat_guard<E>(
    request: &RestartZone<'_>,
    listed_head: Option<&Oid>,
    record: &FolderRecord,
    existing: &FolderRecord,
    merge_clear: bool,
    zone: &str,
    log: impl FnOnce() -> Result<Vec<OpRecord>, E>,
) -> Result<Option<String>, E> {
    if request.key.is_some() || listed_head != Some(request.start) || record != existing || !merge_clear {
        return Ok(None);
    }
    Ok(restart_repeat_key(&log()?, zone, request.start))
}
