use wuji_types::{SaveOutcome, SavedPath, SavedWithSnapshot, SnapshotOutcome};
use wuji_types::Oid;
use wuji_types::ChangeId;

pub(crate) fn saved_with_snapshot_from(
    snap: SnapshotOutcome,
    commit: Oid,
    written: bool,
    change_id: Option<ChangeId>,
    saved: Vec<SavedPath>,
) -> SavedWithSnapshot {
    SavedWithSnapshot {
        outcome: SaveOutcome { commit, tree: snap.tree, written, change_id, refused: snap.refused, saved },
    }
}
