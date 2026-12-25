// codechi:test zut
use crate::{SaveFromSnapshotCall, SnapshotMemory};
use wuji_api::SnapshotOps;
use wuji_types::{Oid, SaveOutcome, SaveRule, SavedWithSnapshot, SnapshotOutcome, SnapshotTarget};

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

#[test]
fn save_from_snapshot_calls() {
    let snapshot = SnapshotMemory::new();
    snapshot.answer_save_from_snapshot(Ok(SavedWithSnapshot { outcome: save_outcome() }));
    snapshot.answer_save_from_snapshot(Ok(SavedWithSnapshot { outcome: save_outcome() }));
    let rows = [("one", "Add a.", PARENT, true, "*.pem"), ("two", "Add b.", COMMIT, false, "*.key")];
    for (request, sentence, built_on, written, pattern) in rows {
        let snap = snapshot_outcome(written);
        let _ =
            snapshot.save_from_snapshot(&target(request), sentence, &oid(built_on), snap, &refusing(pattern));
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
