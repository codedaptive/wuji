use crate::contract::StoreOwner;
use std::time::Duration;

pub fn unix_nanos_never_goes_back<O: StoreOwner>(make: impl Fn() -> O) {
    let owner = make();
    let store = owner.store();
    let a = store.clock.unix_nanos();
    let b = store.clock.unix_nanos();
    let before = store.clock.unix_nanos();
    assert!(a > 1_577_836_800_000_000_000);
    assert!(b >= a);
    assert!(before >= b);

    store.clock.sleep(Duration::from_millis(20));
    assert!(store.clock.unix_nanos().saturating_sub(before) >= 20_000_000);
}
