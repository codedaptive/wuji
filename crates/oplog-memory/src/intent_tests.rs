// codechi:test zut
use crate::{intent, test_git::test_git, test_op::test_op};
use wuji_types::OpPhase;

#[test]
fn intent() {
    let git = test_git();
    let op = test_op(&git);
    let values = vec![("a".into(), "b".into())];
    let entry = intent::intent(&op, &values);
    assert_eq!(entry.record.op_id, "op-1");
    assert_eq!(entry.record.key, "topic");
    assert_eq!(entry.record.kind, "move");
    assert_eq!(entry.record.actor, "tester");
    assert_eq!(entry.record.reason, "create topic");
    assert_eq!(entry.record.at, 10);
    assert_eq!(entry.record.moves, op.moves);
    assert_eq!(entry.record.phase, OpPhase::Intent);
    assert_eq!(entry.record.result, None);
    assert_eq!(entry.values, values);
}
