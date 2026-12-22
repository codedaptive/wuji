use crate::contract::StoreOwner;

pub fn read_back_is_newest_first_and_stops_on_false<O: StoreOwner>(make: impl Fn() -> O) {
    let owner = make();
    let store = owner.store();
    store.log.append(b"one").unwrap();
    store.log.append(b"two").unwrap();
    store.log.append(b"three").unwrap();
    let mut lines = Vec::new();
    store.log.read_back(&mut |line| {
        lines.push(line.to_vec());
        true
    }).unwrap();
    assert_eq!(lines, [b"three".to_vec(), b"two".to_vec(), b"one".to_vec()]);
    lines.clear();
    store.log.read_back(&mut |line| {
        lines.push(line.to_vec());
        false
    }).unwrap();
    assert_eq!(lines, [b"three".to_vec()]);
}
