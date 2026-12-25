use wuji_types::SnapshotTarget;

pub fn request_target(zone: &str, attempt: Option<u32>) -> SnapshotTarget {
    SnapshotTarget::Request { zone: zone.into(), request: "request-17".into(), attempt, actor: "snapshot-caller".into() }
}
