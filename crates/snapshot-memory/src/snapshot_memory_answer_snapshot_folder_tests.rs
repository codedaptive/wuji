// codechi:test zut
use crate::SnapshotMemory;
use wuji_api::SnapshotOps;
use wuji_types::{Oid, SnapshotError, SnapshotOutcome, SnapshotTarget};

const COMMIT: &str = "2222222222222222222222222222222222222222";
const TREE: &str = "3333333333333333333333333333333333333333";

fn oid(text: &str) -> Oid {
    Oid::parse(text).unwrap()
}

fn target(request: &str) -> SnapshotTarget {
    SnapshotTarget { zone: "docs".into(), request: request.into(), attempt: Some(2), actor: "lead".into() }
}

fn snapshot_outcome(written: bool) -> SnapshotOutcome {
    SnapshotOutcome { commit: oid(COMMIT), tree: oid(TREE), written, refused: vec![], formatted: None }
}

fn bad_target(reason: &str) -> SnapshotError {
    SnapshotError::BadTarget { reason: reason.into() }
}

#[test]
fn answer_snapshot_folder() {
    let snapshot = SnapshotMemory::new();
    snapshot.answer_snapshot_folder(Ok(snapshot_outcome(true)));
    snapshot.answer_snapshot_folder(Err(bad_target("second")));
    let rows = [
        (
            "one",
            vec!["out".to_string()],
            10,
            concat!(
                r#"Ok(SnapshotOutcome { commit: Oid("2222222222222222222222222222222222222222"), "#,
                r#"tree: Oid("3333333333333333333333333333333333333333"), written: true, refused: [], "#,
                "formatted: None })"
            ),
        ),
        ("two", vec![], 20, r#"Err(BadTarget { reason: "second" })"#),
    ];
    for (request, folders, cap, expected) in rows {
        let answer = snapshot.snapshot_folder(&target(request), &folders, cap);
        assert_eq!(format!("{answer:?}"), expected, "{request}");
    }
}
