// codechi:test zut
use crate::{SaveCall, SnapshotMemory};
use wuji_api::SnapshotOps;
use wuji_types::{Oid, SaveOutcome, SaveRule, SnapshotTarget};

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
