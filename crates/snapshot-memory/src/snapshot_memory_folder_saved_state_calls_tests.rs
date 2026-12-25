// codechi:test zut
use crate::{FolderSavedStateCall, SnapshotMemory};
use wuji_api::SnapshotOps;
use wuji_types::{Oid, SavedState, SnapshotTarget};

const TREE: &str = "3333333333333333333333333333333333333333";

fn oid(text: &str) -> Oid {
    Oid::parse(text).unwrap()
}

fn target(request: &str) -> SnapshotTarget {
    SnapshotTarget { zone: "docs".into(), request: request.into(), attempt: Some(2), actor: "lead".into() }
}

#[test]
fn folder_saved_state_calls() {
    let snapshot = SnapshotMemory::new();
    snapshot.answer_folder_saved_state(Ok(SavedState { saved: true, tree: oid(TREE), refused: vec![] }));
    snapshot.answer_folder_saved_state(Ok(SavedState { saved: true, tree: oid(TREE), refused: vec![] }));
    let _ = snapshot.folder_saved_state(&target("one"), &["out".to_string()], 10);
    let _ = snapshot.folder_saved_state(&target("two"), &[], 20);
    assert_eq!(snapshot.folder_saved_state_calls(), vec![
        FolderSavedStateCall { target: target("one"), extra_folders: vec!["out".into()], size_cap: 10 },
        FolderSavedStateCall { target: target("two"), extra_folders: vec![], size_cap: 20 },
    ]);
}
