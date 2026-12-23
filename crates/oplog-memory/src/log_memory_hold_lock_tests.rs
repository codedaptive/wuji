use crate::{test_git::test_git, LogMemory};
use wuji_api::LogOps;
use crate::test_op::test_op;
use wuji_types::{LockError, LockName, LockRecord, OplogError};

#[test]
fn hold_lock() {
    let git = test_git();
    let log = LogMemory::new(&git);
    let other = LockRecord {
        pid: 42, host: "other".into(), key: "busy".into(), since: 7, start: None,
    };
    log.hold_lock(&LockName::Oplog, other.clone());
    assert!(matches!(log.apply(&test_op(&git)),
        Err(OplogError::Lock(LockError::Held { holder, removed_guards, .. }))
        if holder == other && removed_guards.is_empty()));
    assert!(log.read_op_log().unwrap().records.is_empty());
}
