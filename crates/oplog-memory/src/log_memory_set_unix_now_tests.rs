use crate::{test_git::test_git, LogMemory};
use wuji_api::LogOps;
use crate::test_op::test_op;
use wuji_types::OpPhase;

#[test]
fn set_unix_now() {
    let git = test_git();
    let log = LogMemory::new(&git);
    log.set_unix_now(123);
    log.apply(&test_op(&git)).unwrap();
    let records = log.read_op_log().unwrap().records;
    assert_eq!(records[0].phase, OpPhase::Intent);
    assert_eq!(records[0].at, 10);
    assert_eq!(records[1].at, 123);
    assert_eq!(log.unix_now(), 123);
}
