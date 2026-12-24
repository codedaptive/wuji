// codechi:test zut
use crate::SnapshotMemory;
use std::path::PathBuf;
use wuji_api::SnapshotOps;
use wuji_types::{CommitPathsError, CommitPathsFailure, CommitPathsOutcome, Oid};

#[test]
fn answer_commit_paths() {
    let snapshot = SnapshotMemory::new();
    snapshot.answer_commit_paths(Ok(CommitPathsOutcome::Committed {
        commit: Oid::parse("2222222222222222222222222222222222222222").unwrap(),
        tree: Oid::parse("3333333333333333333333333333333333333333").unwrap(),
    }));
    snapshot.answer_commit_paths(Err(CommitPathsFailure::Paths(CommitPathsError::NotAdded {
        path: PathBuf::from("b.txt"),
    })));
    let expected = [
        concat!(
            r#"Ok(Committed { commit: Oid("2222222222222222222222222222222222222222"), "#,
            r#"tree: Oid("3333333333333333333333333333333333333333") })"#
        ),
        r#"Err(Paths(NotAdded { path: "b.txt" }))"#,
    ];
    let parent = Oid::parse("1111111111111111111111111111111111111111").unwrap();
    for (call, expected) in expected.into_iter().enumerate() {
        let answer = snapshot.commit_paths(&parent, &[PathBuf::from("a.txt")], "save");
        assert_eq!(format!("{answer:?}"), expected, "call {call}");
    }
}
