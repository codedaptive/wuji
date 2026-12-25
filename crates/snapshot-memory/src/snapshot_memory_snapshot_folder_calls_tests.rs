// codechi:test zut
use crate::{SnapshotFolderCall, SnapshotMemory};
use wuji_api::SnapshotOps;
use wuji_types::{Oid, SnapshotOutcome, SnapshotTarget};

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
