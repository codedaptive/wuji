use crate::contract::StoreOwner;

pub fn appends_read_back_in_order<O: StoreOwner>(make: impl Fn() -> O) {
    let owner = make();
    let store = owner.store();
    store.log.append(b"one").unwrap();
    store.log.append(b"two").unwrap();
    assert_eq!(store.log.read().unwrap(), Some(b"one\ntwo\n".to_vec()));
}
