// codechi:test zut
use crate::test_support::{bad_target, refusing, save_outcome, target};
use crate::SnapshotMemory;
use wuji_api::SnapshotOps;
use wuji_types::SaveError;

#[test]
fn answer_save() {
    let snapshot = SnapshotMemory::new();
    snapshot.answer_save(Ok(save_outcome()));
    snapshot.answer_save(Err(SaveError::Snapshot(bad_target("second"))));
    let rows = [
        (
            "one",
            "Add a.",
            vec!["out".to_string()],
            10,
            "*.pem",
            concat!(
                r#"Ok(SaveOutcome { commit: Oid("2222222222222222222222222222222222222222"), "#,
                r#"tree: Oid("3333333333333333333333333333333333333333"), written: true, change_id: None, "#,
                "refused: [], saved: [] })"
            ),
        ),
        ("two", "Add b.", vec![], 20, "*.key", r#"Err(Snapshot(BadTarget { reason: "second" }))"#),
    ];
    for (request, sentence, folders, cap, pattern, expected) in rows {
        let answer = snapshot.save(&target(request), sentence, &folders, cap, &refusing(pattern));
        assert_eq!(format!("{answer:?}"), expected, "{request}");
    }
}
