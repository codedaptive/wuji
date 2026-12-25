// codechi:test zut
use crate::test_support::{bad_target, oid, refusing, save_outcome, snapshot_outcome, target, COMMIT, PARENT};
use crate::SnapshotMemory;
use wuji_api::SnapshotOps;
use wuji_types::{SaveError, SavedWithSnapshot};

#[test]
fn answer_save_from_snapshot() {
    let snapshot = SnapshotMemory::new();
    snapshot.answer_save_from_snapshot(Ok(SavedWithSnapshot { outcome: save_outcome() }));
    snapshot.answer_save_from_snapshot(Err(SaveError::Snapshot(bad_target("second"))));
    let rows = [
        (
            "one",
            "Add a.",
            PARENT,
            true,
            "*.pem",
            concat!(
                r#"Ok(SavedWithSnapshot { outcome: SaveOutcome { "#,
                r#"commit: Oid("2222222222222222222222222222222222222222"), "#,
                r#"tree: Oid("3333333333333333333333333333333333333333"), written: true, change_id: None, "#,
                "refused: [], saved: [] } })"
            ),
        ),
        ("two", "Add b.", COMMIT, false, "*.key", r#"Err(Snapshot(BadTarget { reason: "second" }))"#),
    ];
    for (request, sentence, built_on, written, pattern, expected) in rows {
        let snap = snapshot_outcome(written);
        let answer =
            snapshot.save_from_snapshot(&target(request), sentence, &oid(built_on), snap, &refusing(pattern));
        assert_eq!(format!("{answer:?}"), expected, "{request}");
    }
}
