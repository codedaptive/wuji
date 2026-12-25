// codechi:test zut
use crate::SnapshotMemory;
use std::path::PathBuf;
use wuji_api::SnapshotOps;
use wuji_types::{CommitPathsOutcome, Oid, SaveRule, SnapshotOutcome, SnapshotTarget};

const PARENT: &str = "1111111111111111111111111111111111111111";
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

#[test]
#[should_panic(expected = "SnapshotMemory::save has no answer left")]
fn save_with_no_answer_left_panics() {
    let _ = SnapshotMemory::new().save(&target("one"), "Add a.", &[], 10, &SaveRule::default());
}

#[test]
#[should_panic(expected = "SnapshotMemory::save_from_snapshot has no answer left")]
fn save_from_snapshot_with_no_answer_left_panics() {
    let _ = SnapshotMemory::new().save_from_snapshot(
        &target("one"),
        "Add a.",
        &oid(PARENT),
        snapshot_outcome(true),
        &SaveRule::default(),
    );
}

#[test]
#[should_panic(expected = "SnapshotMemory::snapshot_folder has no answer left")]
fn snapshot_folder_with_no_answer_left_panics() {
    let snapshot = SnapshotMemory::new();
    snapshot.answer_snapshot_folder_formatted(Ok(snapshot_outcome(true)));
    let _ = snapshot.snapshot_folder(&target("one"), &[], 10);
}

#[test]
#[should_panic(expected = "SnapshotMemory::snapshot_folder_formatted has no answer left")]
fn snapshot_folder_formatted_with_no_answer_left_panics() {
    let snapshot = SnapshotMemory::new();
    snapshot.answer_snapshot_folder(Ok(snapshot_outcome(true)));
    let _ = snapshot.snapshot_folder_formatted(&target("one"), &[], 10, None);
}

#[test]
#[should_panic(expected = "SnapshotMemory::folder_saved_state has no answer left")]
fn folder_saved_state_with_no_answer_left_panics() {
    let _ = SnapshotMemory::new().folder_saved_state(&target("one"), &[], 10);
}

#[test]
#[should_panic(expected = "SnapshotMemory::saved_paths has no answer left")]
fn saved_paths_with_no_answer_left_panics() {
    let _ = SnapshotMemory::new().saved_paths(&oid(PARENT), &oid(TREE));
}
