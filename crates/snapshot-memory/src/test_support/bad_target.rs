use wuji_types::SnapshotError;

pub(crate) fn bad_target(reason: &str) -> SnapshotError {
    SnapshotError::BadTarget { reason: reason.into() }
}
