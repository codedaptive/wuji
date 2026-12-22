// codechi:test zut
use crate::Memory;
use std::path::Path;

#[test]
fn log_bytes() {
    let memory = Memory::new(Path::new("repo/common"));
    memory.set_log_bytes(b"one\ntor");
    assert_eq!(memory.log_bytes().unwrap(), b"one\ntor");
    memory.store().log.append(b"two").unwrap();
    assert_eq!(memory.log_bytes().unwrap(), b"one\ntor\ntwo\n");
}
