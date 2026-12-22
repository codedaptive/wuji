use crate::contract::StoreOwner;

pub fn publish_makes_the_name_readable<O: StoreOwner>(make: impl Fn() -> O) {
    let owner = make();
    let store = owner.store();
    assert!(store.locks.publish("zone-a.lock", "holder 1").unwrap());
    assert_eq!(store.locks.read("zone-a.lock").unwrap().as_deref(), Some("holder 1"));
}
