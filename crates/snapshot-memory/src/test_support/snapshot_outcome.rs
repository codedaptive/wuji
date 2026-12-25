use crate::test_support::{oid, COMMIT, TREE};
use wuji_types::SnapshotOutcome;

pub(crate) fn snapshot_outcome(written: bool) -> SnapshotOutcome {
    SnapshotOutcome { commit: oid(COMMIT), tree: oid(TREE), written, refused: vec![], formatted: None }
}
