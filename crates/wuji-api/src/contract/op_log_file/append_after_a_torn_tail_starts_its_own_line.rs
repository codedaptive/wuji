use crate::contract::StoreOwner;

pub fn append_after_a_torn_tail_starts_its_own_line<O, W>(make: impl Fn() -> O, write_log: W)
where
    O: StoreOwner,
    W: Fn(&O, &[u8]),
{
    let owner = make();
    let store = owner.store();
    write_log(&owner, b"one\ntor");
    store.log.append(b"two").unwrap();
    assert_eq!(store.log.read().unwrap(), Some(b"one\ntor\ntwo\n".to_vec()));
    let mut lines = Vec::new();
    store.log.read_back(&mut |line| {
        lines.push(line.to_vec());
        true
    }).unwrap();
    assert_eq!(lines, [b"two".to_vec(), b"tor".to_vec(), b"one".to_vec()]);
}
