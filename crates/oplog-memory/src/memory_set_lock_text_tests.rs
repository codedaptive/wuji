// codechi:test zut
use crate::Memory;
use std::path::Path;

#[test]
fn set_lock_text() {
    let memory = Memory::new(Path::new("repo/common"));
    let locks = memory.store().locks;
    locks.publish("zone", "first").unwrap();
    memory.set_lock_text("zone", "replacement");
    assert!(!locks.publish("zone", "other").unwrap());
    assert_eq!(locks.read("zone").unwrap().as_deref(), Some("replacement"));
}
