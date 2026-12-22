use crate::contract::StoreOwner;

pub fn read_of_an_absent_name_is_none<O: StoreOwner>(make: impl Fn() -> O) {
    let owner = make();
    let store = owner.store();
    assert_eq!(store.locks.read("absent.lock").unwrap(), None);
}
