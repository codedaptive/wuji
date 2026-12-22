// codechi:test zut
use crate::Memory;
use std::path::Path;

#[test]
fn lock_files() {
    let memory = Memory::new(Path::new("repo/common"));
    let locks = memory.store().locks;
    locks.publish("b", "second").unwrap();
    memory.set_lock_text("a", "first");
    locks.publish("c", "third").unwrap();
    locks.remove("b").unwrap();
    assert_eq!(memory.lock_files(), [
        ("a".into(), "first".into()),
        ("c".into(), "third".into()),
    ].into());
}
