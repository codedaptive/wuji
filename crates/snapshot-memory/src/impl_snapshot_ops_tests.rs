// codechi:test zut
use crate::SnapshotMemory;
use std::path::PathBuf;
use wuji_api::SnapshotOps;
use wuji_types::{CommitPathsOutcome, Oid};

const PARENT: &str = "1111111111111111111111111111111111111111";
const COMMIT: &str = "2222222222222222222222222222222222222222";
const TREE: &str = "3333333333333333333333333333333333333333";

#[test]
fn commit_paths() {
    let rows: [(&str, &[&str], &str, usize); 4] = [
        ("absolute", &["src/a.txt", "/etc/passwd", "../up"], r#"Err(Paths(Absolute { path: "/etc/passwd" }))"#, 1),
        ("parent part", &["src/a.txt", "src/../../x"], r#"Err(Paths(ParentPart { path: "src/../../x" }))"#, 1),
        ("empty", &[], "Ok(Same)", 1),
        (
            "relative",
            &["src/a.txt"],
            concat!(
                r#"Ok(Committed { commit: Oid("2222222222222222222222222222222222222222"), "#,
                r#"tree: Oid("3333333333333333333333333333333333333333") })"#
            ),
            0,
        ),
    ];
    for (name, paths, expected, left) in rows {
        let snapshot = SnapshotMemory::new();
        snapshot.answer_commit_paths(Ok(CommitPathsOutcome::Committed {
            commit: Oid::parse(COMMIT).unwrap(),
            tree: Oid::parse(TREE).unwrap(),
        }));
        let paths: Vec<PathBuf> = paths.iter().map(PathBuf::from).collect();
        let answer = snapshot.commit_paths(&Oid::parse(PARENT).unwrap(), &paths, "save");
        assert_eq!(format!("{answer:?}"), expected, "{name}");
        assert_eq!(snapshot.answers.borrow().len(), left, "{name}");
    }
}

#[test]
#[should_panic(expected = "SnapshotMemory::commit_paths")]
fn commit_paths_with_no_answer_left_panics() {
    let snapshot = SnapshotMemory::new();
    snapshot.answer_commit_paths(Ok(CommitPathsOutcome::Same));
    let paths = [PathBuf::from("src/a.txt")];
    let _ = snapshot.commit_paths(&Oid::parse(PARENT).unwrap(), &paths, "first");
    let _ = snapshot.commit_paths(&Oid::parse(PARENT).unwrap(), &paths, "second");
}
