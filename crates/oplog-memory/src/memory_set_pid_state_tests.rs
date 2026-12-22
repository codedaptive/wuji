// codechi:test zut
use crate::Memory;
use std::path::Path;
use wuji_types::PidState;

#[test]
fn set_pid_state() {
    let memory = Memory::new(Path::new("repo/common"));
    let probe = memory.store().pids;
    for (state, alive) in [
        (PidState::Alive(Some(8)), true),
        (PidState::Zombie, false),
        (PidState::Alive(None), true),
        (PidState::Dead, false),
    ] {
        memory.set_pid_state(42, state);
        assert_eq!(probe.pid_state(42), state);
        assert_eq!(probe.pid_alive(42), alive, "{state:?}");
    }
}
