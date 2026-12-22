use crate::contract::StoreOwner;

pub fn second_publish_is_false_and_keeps_the_text<O: StoreOwner>(make: impl Fn() -> O) {
    let owner = make();
    let store = owner.store();
    assert!(store.locks.publish("x.lock", "first").unwrap());
    assert!(!store.locks.publish("x.lock", "second").unwrap());
    assert_eq!(store.locks.read("x.lock").unwrap().as_deref(), Some("first"));
}
