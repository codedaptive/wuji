use crate::{test_git::test_git, LogMemory};
use wuji_api::LogOps;
use wuji_types::PidState;

#[test]
fn new() {
    let git = test_git();
    let log = LogMemory::new(&git);
    assert_eq!(log.unix_now(), 1_767_225_600);
    assert!(log.read_op_log().unwrap().records.is_empty());
    assert_eq!(log.pids().pid_state(1), PidState::Alive(None));
    assert_eq!(log.pids().pid_state(4242), PidState::Dead);
}
