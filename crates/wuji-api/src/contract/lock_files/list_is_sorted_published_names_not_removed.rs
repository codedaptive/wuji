use crate::contract::StoreOwner;

pub fn list_is_sorted_published_names_not_removed<O: StoreOwner>(make: impl Fn() -> O) {
    let owner = make();
    let store = owner.store();
    assert!(store.locks.list().unwrap().is_empty());
    for name in ["c.lock", "a.lock", "b.lock"] {
        assert!(store.locks.publish(name, "holder").unwrap());
    }
    assert!(store.locks.remove("b.lock").unwrap());
    assert_eq!(store.locks.list().unwrap(), ["a.lock", "c.lock"]);
}
