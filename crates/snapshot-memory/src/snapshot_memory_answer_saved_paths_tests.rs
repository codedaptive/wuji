// codechi:test zut
use crate::SnapshotMemory;
use wuji_api::SnapshotOps;
use wuji_types::{Oid, SavedChange, SavedPath, SnapshotError};

const PARENT: &str = "1111111111111111111111111111111111111111";
const COMMIT: &str = "2222222222222222222222222222222222222222";
const TREE: &str = "3333333333333333333333333333333333333333";

fn oid(text: &str) -> Oid {
    Oid::parse(text).unwrap()
}

fn bad_target(reason: &str) -> SnapshotError {
    SnapshotError::BadTarget { reason: reason.into() }
}

#[test]
fn answer_saved_paths() {
    let snapshot = SnapshotMemory::new();
    snapshot.answer_saved_paths(Ok(vec![SavedPath { path: "a.txt".into(), change: SavedChange::Added }]));
    snapshot.answer_saved_paths(Err(bad_target("second")));
    let rows = [
        (PARENT, TREE, r#"Ok([SavedPath { path: "a.txt", change: Added }])"#),
        (COMMIT, PARENT, r#"Err(BadTarget { reason: "second" })"#),
    ];
    for (head_tree, tree, expected) in rows {
        let answer = snapshot.saved_paths(&oid(head_tree), &oid(tree));
        assert_eq!(format!("{answer:?}"), expected, "{head_tree}");
    }
}
