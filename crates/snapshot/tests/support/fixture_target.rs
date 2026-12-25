use super::request_target;
use wuji_types::SnapshotTarget;

pub fn fixture_target() -> SnapshotTarget {
    request_target("snapshot-zone", None)
}
