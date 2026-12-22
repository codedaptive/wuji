// codechi:test zut
use crate::Memory;
use std::path::Path;
use std::time::Duration;
use wuji_types::PidState;

#[test]
fn new() {
    let memory = Memory::new(Path::new("repo/common"));
    let store = memory.store();
    assert_eq!(store.log.read().unwrap(), None);
    assert!(store.locks.list().unwrap().is_empty());
    assert_eq!(store.log.path(), Path::new("repo/common/wuji/oplog.jsonl"));
    assert_eq!(store.locks.path("x"), Path::new("repo/common/wuji/locks/x"));
    assert_eq!(store.clock.unix_nanos(), 1_767_225_600_000_000_000);
    assert_eq!(store.clock.monotonic(), Duration::ZERO);
    assert!(store.pids.pid_alive(store.process.pid()));
    assert_eq!(store.pids.pid_state(999), PidState::Dead);
}
