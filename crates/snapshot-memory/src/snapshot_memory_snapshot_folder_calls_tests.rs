// codechi:test zut
use crate::test_support::{snapshot_outcome, target};
use crate::{SnapshotFolderCall, SnapshotMemory};
use wuji_api::SnapshotOps;

#[test]
fn snapshot_folder_calls() {
    let snapshot = SnapshotMemory::new();
    snapshot.answer_snapshot_folder(Ok(snapshot_outcome(true)));
    snapshot.answer_snapshot_folder(Ok(snapshot_outcome(true)));
    let _ = snapshot.snapshot_folder(&target("one"), &["out".to_string()], 10);
    let _ = snapshot.snapshot_folder(&target("two"), &[], 20);
    assert_eq!(snapshot.snapshot_folder_calls(), vec![
        SnapshotFolderCall { target: target("one"), extra_folders: vec!["out".into()], size_cap: 10 },
        SnapshotFolderCall { target: target("two"), extra_folders: vec![], size_cap: 20 },
    ]);
}
