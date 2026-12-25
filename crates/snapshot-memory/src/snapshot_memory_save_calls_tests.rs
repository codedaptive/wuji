// codechi:test zut
use crate::test_support::{refusing, save_outcome, target};
use crate::{SaveCall, SnapshotMemory};
use wuji_api::SnapshotOps;

#[test]
fn save_calls() {
    let snapshot = SnapshotMemory::new();
    snapshot.answer_save(Ok(save_outcome()));
    snapshot.answer_save(Ok(save_outcome()));
    let _ = snapshot.save(&target("one"), "Add a.", &["out".to_string()], 10, &refusing("*.pem"));
    let _ = snapshot.save(&target("two"), "Add b.", &[], 20, &refusing("*.key"));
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
