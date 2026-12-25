// codechi:test zut
use crate::SnapshotMemory;
use wuji_api::SnapshotOps;
use wuji_types::{Oid, SavedState, SnapshotError, SnapshotTarget};

const TREE: &str = "3333333333333333333333333333333333333333";

fn oid(text: &str) -> Oid {
    Oid::parse(text).unwrap()
}

fn target(request: &str) -> SnapshotTarget {
    SnapshotTarget { zone: "docs".into(), request: request.into(), attempt: Some(2), actor: "lead".into() }
}

fn bad_target(reason: &str) -> SnapshotError {
    SnapshotError::BadTarget { reason: reason.into() }
}

#[test]
fn answer_folder_saved_state() {
    let snapshot = SnapshotMemory::new();
    snapshot.answer_folder_saved_state(Ok(SavedState { saved: true, tree: oid(TREE), refused: vec![] }));
    snapshot.answer_folder_saved_state(Err(bad_target("second")));
    let rows = [
        (
            "one",
            vec!["out".to_string()],
            10,
            r#"Ok(SavedState { saved: true, tree: Oid("3333333333333333333333333333333333333333"), refused: [] })"#,
        ),
        ("two", vec![], 20, r#"Err(BadTarget { reason: "second" })"#),
    ];
    for (request, folders, cap, expected) in rows {
        let answer = snapshot.folder_saved_state(&target(request), &folders, cap);
        assert_eq!(format!("{answer:?}"), expected, "{request}");
    }
}
