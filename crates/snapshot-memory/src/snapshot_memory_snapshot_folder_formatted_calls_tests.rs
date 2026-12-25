// codechi:test zut
use crate::{SnapshotFolderFormattedCall, SnapshotMemory};
use std::time::Duration;
use wuji_api::SnapshotOps;
use wuji_types::{Formatter, Oid, SnapshotOutcome, SnapshotTarget};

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
fn snapshot_folder_formatted_calls() {
    let snapshot = SnapshotMemory::new();
    snapshot.answer_snapshot_folder_formatted(Ok(snapshot_outcome(false)));
    snapshot.answer_snapshot_folder_formatted(Ok(snapshot_outcome(false)));
    let formatter =
        Formatter { program: "fmt".into(), args: vec!["--".into()], timeout: Duration::from_secs(5) };
    let _ = snapshot.snapshot_folder_formatted(&target("one"), &["out".to_string()], 10, Some(&formatter));
    let _ = snapshot.snapshot_folder_formatted(&target("two"), &[], 20, None);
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
