use crate::contract::StoreOwner;
use std::time::Duration;

pub fn monotonic_advances_by_at_least_the_sleep<O: StoreOwner>(make: impl Fn() -> O) {
    let owner = make();
    let store = owner.store();
    let start = store.clock.monotonic();
    store.clock.sleep(Duration::from_millis(20));
    assert!(store.clock.monotonic() - start >= Duration::from_millis(20));
}
