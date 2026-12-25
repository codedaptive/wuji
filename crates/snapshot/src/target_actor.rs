use wuji_types::SnapshotTarget;

pub(crate) fn target_actor(target: &SnapshotTarget) -> &str {
    match target {
        SnapshotTarget::Request { actor, .. } | SnapshotTarget::Checkout { actor, .. } => actor,
    }
}
