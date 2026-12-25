// codechi:test zut
use crate::SnapshotMemory;
use wuji_api::SnapshotOps;
use wuji_types::{Oid, SaveError, SaveOutcome, SaveRule, SnapshotError, SnapshotTarget};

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
