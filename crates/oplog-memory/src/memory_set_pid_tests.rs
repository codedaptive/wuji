// codechi:test zut
use crate::Memory;
use std::path::Path;
use wuji_types::PidState;

#[test]
fn set_pid() {
    let memory = Memory::new(Path::new("repo/common"));
    let store = memory.store();
    memory.set_pid_state(77, PidState::Zombie);
    memory.set_pid(77);
    assert_eq!(store.process.pid(), 77);
    assert!(store.pids.pid_alive(77));
}
