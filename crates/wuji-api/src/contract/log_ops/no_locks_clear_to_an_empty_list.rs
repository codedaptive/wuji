use crate::contract::LogOwner;
use crate::LogOps;

pub fn no_locks_clear_to_an_empty_list<O: LogOwner>(make: impl Fn() -> O) {
    let owner = make();
    assert!(owner.log().clear_dead_locks(&[]).unwrap().is_empty());
}
