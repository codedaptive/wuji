use crate::previous_snapshot::PreviousSnapshot;
use crate::snapshot_decision::SnapshotDecision;
use wuji_types::Oid;

pub(crate) fn decide_snapshot(tree: &Oid, previous: Option<&PreviousSnapshot>) -> SnapshotDecision {
    match previous {
        Some(previous) if previous.tree == *tree => SnapshotDecision::Unchanged(previous.commit.clone()),
        _ => SnapshotDecision::Write,
    }
}
