use wuji_types::SnapshotTarget;

pub fn fixture_target() -> SnapshotTarget {
    SnapshotTarget { zone: "snapshot-zone".into(), request: "request-17".into(), attempt: None, actor: "snapshot-caller".into() }
}
