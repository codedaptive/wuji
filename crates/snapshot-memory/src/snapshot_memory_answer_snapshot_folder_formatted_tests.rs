// codechi:test zut
use crate::SnapshotMemory;
use std::time::Duration;
use wuji_api::SnapshotOps;
use wuji_types::{Formatter, Oid, SnapshotError, SnapshotOutcome, SnapshotTarget};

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
fn answer_snapshot_folder_formatted() {
    let snapshot = SnapshotMemory::new();
    snapshot.answer_snapshot_folder_formatted(Ok(snapshot_outcome(false)));
    snapshot.answer_snapshot_folder_formatted(Err(bad_target("second")));
    let formatter =
        Formatter { program: "fmt".into(), args: vec!["--".into()], timeout: Duration::from_secs(5) };
    let rows = [
        (
            "one",
            vec!["out".to_string()],
            10,
            Some(&formatter),
            concat!(
                r#"Ok(SnapshotOutcome { commit: Oid("2222222222222222222222222222222222222222"), "#,
                r#"tree: Oid("3333333333333333333333333333333333333333"), written: false, refused: [], "#,
                "formatted: None })"
            ),
        ),
        ("two", vec![], 20, None, r#"Err(BadTarget { reason: "second" })"#),
    ];
    for (request, folders, cap, formatter, expected) in rows {
        let answer = snapshot.snapshot_folder_formatted(&target(request), &folders, cap, formatter);
        assert_eq!(format!("{answer:?}"), expected, "{request}");
    }
}
