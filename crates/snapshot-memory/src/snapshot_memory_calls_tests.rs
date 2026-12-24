// codechi:test zut
use crate::{CommitPathsCall, SnapshotMemory};
use std::path::PathBuf;
use wuji_api::SnapshotOps;
use wuji_types::{CommitPathsOutcome, Oid};

#[test]
fn calls() {
    let snapshot = SnapshotMemory::new();
    snapshot.answer_commit_paths(Ok(CommitPathsOutcome::Same));
    let first = Oid::parse("1111111111111111111111111111111111111111").unwrap();
    let second = Oid::parse("4444444444444444444444444444444444444444").unwrap();
    let _ = snapshot.commit_paths(&first, &[PathBuf::from("/etc/passwd")], "refused");
    let _ = snapshot.commit_paths(&second, &[], "empty");
    let _ = snapshot.commit_paths(&first, &[PathBuf::from("src/a.txt"), PathBuf::from("b.txt")], "kept");
    assert_eq!(snapshot.calls(), vec![
        CommitPathsCall {
            parent: Oid::parse("1111111111111111111111111111111111111111").unwrap(),
            paths: vec![PathBuf::from("/etc/passwd")],
            message: "refused".to_string(),
        },
        CommitPathsCall {
            parent: Oid::parse("4444444444444444444444444444444444444444").unwrap(),
            paths: vec![],
            message: "empty".to_string(),
        },
        CommitPathsCall {
            parent: Oid::parse("1111111111111111111111111111111111111111").unwrap(),
            paths: vec![PathBuf::from("src/a.txt"), PathBuf::from("b.txt")],
            message: "kept".to_string(),
        },
    ]);
}
