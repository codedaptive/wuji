// codechi:test zut
use crate::SnapshotMemory;
use wuji_api::SnapshotOps;
use wuji_types::{
    Oid, SaveError, SaveOutcome, SaveRule, SavedWithSnapshot, SnapshotError, SnapshotOutcome, SnapshotTarget,
};

const PARENT: &str = "1111111111111111111111111111111111111111";
const COMMIT: &str = "2222222222222222222222222222222222222222";
const TREE: &str = "3333333333333333333333333333333333333333";

fn oid(text: &str) -> Oid {
    Oid::parse(text).unwrap()
}

fn target(request: &str) -> SnapshotTarget {
    SnapshotTarget { zone: "docs".into(), request: request.into(), attempt: Some(2), actor: "lead".into() }
}

fn refusing(pattern: &str) -> SaveRule {
    SaveRule { allowed: vec!["src".into()], named: vec![], refuse: vec![pattern.into()] }
}

fn snapshot_outcome(written: bool) -> SnapshotOutcome {
    SnapshotOutcome { commit: oid(COMMIT), tree: oid(TREE), written, refused: vec![], formatted: None }
}

fn save_outcome() -> SaveOutcome {
    SaveOutcome {
        commit: oid(COMMIT),
        tree: oid(TREE),
        written: true,
        change_id: None,
        refused: vec![],
        saved: vec![],
    }
}

fn bad_target(reason: &str) -> SnapshotError {
    SnapshotError::BadTarget { reason: reason.into() }
}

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
