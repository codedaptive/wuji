use crate::test_support::{oid, COMMIT, TREE};
use wuji_types::SaveOutcome;

pub(crate) fn save_outcome() -> SaveOutcome {
    SaveOutcome {
        commit: oid(COMMIT),
        tree: oid(TREE),
        written: true,
        change_id: None,
        refused: vec![],
        saved: vec![],
    }
}
