use crate::contract::StoreOwner;
use wuji_types::PidState;

pub fn own_pid_is_alive_and_agrees_with_pid_state<O: StoreOwner>(make: impl Fn() -> O) {
    let owner = make();
    let store = owner.store();
    let pid = store.process.pid();
    assert!(store.pids.pid_alive(pid));
    assert!(matches!(store.pids.pid_state(pid), PidState::Alive(_)));
}
