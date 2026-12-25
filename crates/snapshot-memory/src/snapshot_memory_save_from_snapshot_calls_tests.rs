// codechi:test zut
use crate::test_support::{oid, refusing, save_outcome, snapshot_outcome, target, COMMIT, PARENT};
use crate::{SaveFromSnapshotCall, SnapshotMemory};
use wuji_api::SnapshotOps;
use wuji_types::SavedWithSnapshot;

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
