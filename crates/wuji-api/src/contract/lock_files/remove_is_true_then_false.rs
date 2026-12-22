use crate::contract::StoreOwner;

pub fn remove_is_true_then_false<O: StoreOwner>(make: impl Fn() -> O) {
    let owner = make();
    let store = owner.store();
    assert!(store.locks.publish("x.lock", "holder").unwrap());
    assert!(store.locks.remove("x.lock").unwrap());
    assert!(!store.locks.remove("x.lock").unwrap());
    assert_eq!(store.locks.read("x.lock").unwrap(), None);
}
