use wuji_types::SnapshotTarget;

pub(crate) fn target(request: &str) -> SnapshotTarget {
    SnapshotTarget::Request { zone: "docs".into(), request: request.into(), attempt: Some(2), actor: "lead".into() }
}
