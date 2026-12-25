use wuji_types::{FolderRecord, NeedRecord};

/// The record of `actor` widening the folder `record` describes to `path` at `time`: zone and request from
/// `record`; a gap when `record`'s work_order_paths do not hold `path`, the rule gaps follows.
pub(crate) fn need_record_for(record: &FolderRecord, path: &str, actor: &str, time: u64) -> NeedRecord {
    NeedRecord {
        time,
        zone: record.zone.clone(),
        request: record.request.clone(),
        path: path.to_string(),
        gap: !record.work_order_paths.iter().any(|p| p == path),
        actor: actor.to_string(),
    }
}
