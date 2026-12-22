use crate::contract::StoreOwner;

pub fn two_fills_differ<O: StoreOwner>(make: impl Fn() -> O) {
    let owner = make();
    let store = owner.store();
    let mut first = [0; 16];
    let mut second = [0; 16];
    store.entropy.fill(&mut first).unwrap();
    store.entropy.fill(&mut second).unwrap();
    assert_ne!(first, second);
}
