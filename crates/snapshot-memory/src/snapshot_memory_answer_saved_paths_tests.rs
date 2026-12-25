// codechi:test zut
use crate::test_support::{bad_target, oid, COMMIT, PARENT, TREE};
use crate::SnapshotMemory;
use wuji_api::SnapshotOps;
use wuji_types::{SavedChange, SavedPath};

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
