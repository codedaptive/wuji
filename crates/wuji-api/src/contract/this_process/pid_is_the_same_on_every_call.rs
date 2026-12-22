use crate::contract::StoreOwner;

pub fn pid_is_the_same_on_every_call<O: StoreOwner>(make: impl Fn() -> O) {
    let owner = make();
    let store = owner.store();
    let pid = store.process.pid();
    assert_eq!(store.process.pid(), pid);
}
