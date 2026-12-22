use crate::contract::StoreOwner;

pub fn host_name_is_one_clean_word<O: StoreOwner>(make: impl Fn() -> O) {
    let owner = make();
    let store = owner.store();
    let host = store.process.host_name().unwrap();
    assert!(!host.is_empty());
    assert!(!host.chars().any(|c| c.is_whitespace() || c.is_control()));
}
