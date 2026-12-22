use crate::contract::StoreOwner;

pub fn no_log_reads_none_and_visits_none<O: StoreOwner>(make: impl Fn() -> O) {
    let owner = make();
    let store = owner.store();
    assert_eq!(store.log.read().unwrap(), None);
    let mut visits = 0;
    store.log.read_back(&mut |_| {
        visits += 1;
        true
    }).unwrap();
    assert_eq!(visits, 0);
}
