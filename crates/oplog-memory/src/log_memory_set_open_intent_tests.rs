use crate::{test_git::test_git, LogMemory};
use wuji_api::LogOps;
use crate::test_op::test_op;
use wuji_types::OpPhase;

#[test]
fn set_open_intent() {
    let git = test_git();
    let log = LogMemory::new(&git);
    let op = test_op(&git);
    log.set_open_intent(&op, &[("key".into(), "value".into())]);
    assert_eq!(log.open_intent("op-1").unwrap(), Some(op.moves));
    let entries = log.read_valued_log().unwrap().records;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].record.phase, OpPhase::Intent);
    assert_eq!(entries[0].record.result, None);
    assert_eq!(entries[0].values, [("key".into(), "value".into())]);
}
