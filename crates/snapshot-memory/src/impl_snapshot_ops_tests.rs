// codechi:test zut
use crate::{
    FolderSavedStateCall, SaveCall, SaveFromSnapshotCall, SavedPathsCall, SnapshotFolderCall,
    SnapshotFolderFormattedCall, SnapshotMemory,
};
use std::path::PathBuf;
use std::time::Duration;
use wuji_api::SnapshotOps;
use wuji_types::{
    CommitPathsOutcome, Formatter, Oid, SaveError, SaveOutcome, SaveRule, SavedChange, SavedPath, SavedState,
    SavedWithSnapshot, SnapshotError, SnapshotOutcome, SnapshotTarget,
};

const PARENT: &str = "1111111111111111111111111111111111111111";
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

fn snapshot_outcome(written: bool) -> SnapshotOutcome {
    SnapshotOutcome { commit: oid(COMMIT), tree: oid(TREE), written, refused: vec![], formatted: None }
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
fn save() {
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
    assert_eq!(snapshot.save_calls(), vec![
        SaveCall {
            target: target("one"),
            sentence: "Add a.".into(),
            extra_folders: vec!["out".into()],
            size_cap: 10,
            rule: refusing("*.pem"),
        },
        SaveCall {
            target: target("two"),
            sentence: "Add b.".into(),
            extra_folders: vec![],
            size_cap: 20,
            rule: refusing("*.key"),
        },
    ]);
}

#[test]
#[should_panic(expected = "SnapshotMemory::save has no answer left")]
fn save_with_no_answer_left_panics() {
    let _ = SnapshotMemory::new().save(&target("one"), "Add a.", &[], 10, &SaveRule::default());
}

#[test]
fn save_from_snapshot() {
    let snapshot = SnapshotMemory::new();
    snapshot.answer_save_from_snapshot(Ok(SavedWithSnapshot { outcome: save_outcome() }));
    snapshot.answer_save_from_snapshot(Err(SaveError::Snapshot(bad_target("second"))));
    let rows = [
        (
            "one",
            "Add a.",
            PARENT,
            true,
            "*.pem",
            concat!(
                r#"Ok(SavedWithSnapshot { outcome: SaveOutcome { "#,
                r#"commit: Oid("2222222222222222222222222222222222222222"), "#,
                r#"tree: Oid("3333333333333333333333333333333333333333"), written: true, change_id: None, "#,
                "refused: [], saved: [] } })"
            ),
        ),
        ("two", "Add b.", COMMIT, false, "*.key", r#"Err(Snapshot(BadTarget { reason: "second" }))"#),
    ];
    for (request, sentence, built_on, written, pattern, expected) in rows {
        let snap = snapshot_outcome(written);
        let answer =
            snapshot.save_from_snapshot(&target(request), sentence, &oid(built_on), snap, &refusing(pattern));
        assert_eq!(format!("{answer:?}"), expected, "{request}");
    }
    assert_eq!(snapshot.save_from_snapshot_calls(), vec![
        SaveFromSnapshotCall {
            target: target("one"),
            sentence: "Add a.".into(),
            built_on: oid("1111111111111111111111111111111111111111"),
            snap: snapshot_outcome(true),
            rule: refusing("*.pem"),
        },
        SaveFromSnapshotCall {
            target: target("two"),
            sentence: "Add b.".into(),
            built_on: oid("2222222222222222222222222222222222222222"),
            snap: snapshot_outcome(false),
            rule: refusing("*.key"),
        },
    ]);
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
fn snapshot_folder() {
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
    assert_eq!(snapshot.snapshot_folder_calls(), vec![
        SnapshotFolderCall { target: target("one"), extra_folders: vec!["out".into()], size_cap: 10 },
        SnapshotFolderCall { target: target("two"), extra_folders: vec![], size_cap: 20 },
    ]);
}

#[test]
#[should_panic(expected = "SnapshotMemory::snapshot_folder has no answer left")]
fn snapshot_folder_with_no_answer_left_panics() {
    let snapshot = SnapshotMemory::new();
    snapshot.answer_snapshot_folder_formatted(Ok(snapshot_outcome(true)));
    let _ = snapshot.snapshot_folder(&target("one"), &[], 10);
}

#[test]
fn snapshot_folder_formatted() {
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
    assert_eq!(snapshot.snapshot_folder_formatted_calls(), vec![
        SnapshotFolderFormattedCall {
            target: target("one"),
            extra_folders: vec!["out".into()],
            size_cap: 10,
            formatter: Some(Formatter {
                program: "fmt".into(),
                args: vec!["--".into()],
                timeout: Duration::from_secs(5),
            }),
        },
        SnapshotFolderFormattedCall { target: target("two"), extra_folders: vec![], size_cap: 20, formatter: None },
    ]);
}

#[test]
#[should_panic(expected = "SnapshotMemory::snapshot_folder_formatted has no answer left")]
fn snapshot_folder_formatted_with_no_answer_left_panics() {
    let snapshot = SnapshotMemory::new();
    snapshot.answer_snapshot_folder(Ok(snapshot_outcome(true)));
    let _ = snapshot.snapshot_folder_formatted(&target("one"), &[], 10, None);
}

#[test]
fn folder_saved_state() {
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
    assert_eq!(snapshot.folder_saved_state_calls(), vec![
        FolderSavedStateCall { target: target("one"), extra_folders: vec!["out".into()], size_cap: 10 },
        FolderSavedStateCall { target: target("two"), extra_folders: vec![], size_cap: 20 },
    ]);
}

#[test]
#[should_panic(expected = "SnapshotMemory::folder_saved_state has no answer left")]
fn folder_saved_state_with_no_answer_left_panics() {
    let _ = SnapshotMemory::new().folder_saved_state(&target("one"), &[], 10);
}

#[test]
fn saved_paths() {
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
    assert_eq!(snapshot.saved_paths_calls(), vec![
        SavedPathsCall {
            head_tree: oid("1111111111111111111111111111111111111111"),
            tree: oid("3333333333333333333333333333333333333333"),
        },
        SavedPathsCall {
            head_tree: oid("2222222222222222222222222222222222222222"),
            tree: oid("1111111111111111111111111111111111111111"),
        },
    ]);
}

#[test]
#[should_panic(expected = "SnapshotMemory::saved_paths has no answer left")]
fn saved_paths_with_no_answer_left_panics() {
    let _ = SnapshotMemory::new().saved_paths(&oid(PARENT), &oid(TREE));
}
