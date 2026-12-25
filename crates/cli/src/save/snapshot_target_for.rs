use wuji_types::{FolderKind, FolderRecord, SnapshotTarget};

pub fn snapshot_target_for(record: &FolderRecord, actor: &str) -> Option<SnapshotTarget> {
    let request = record.request.as_ref()?;
    let attempt = match record.kind {
        FolderKind::Attempt(k) => Some(k),
        FolderKind::Request | FolderKind::Zone => None,
    };
    Some(SnapshotTarget::Request {
        zone: record.zone.clone(),
        request: request.clone(),
        attempt,
        actor: actor.to_string(),
    })
}
