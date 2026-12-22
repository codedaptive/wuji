// codechi:test zut
use crate::Memory;
use std::path::Path;

#[test]
fn set_log_bytes() {
    let memory = Memory::new(Path::new("repo/common"));
    memory.set_log_bytes(b"\xff\n\ntor");
    let log = memory.store().log;
    assert_eq!(log.read().unwrap().unwrap(), b"\xff\n\ntor");
    let mut lines = Vec::new();
    log.read_back(&mut |line| {
        lines.push(line.to_vec());
        true
    }).unwrap();
    assert_eq!(lines, [b"tor".to_vec(), vec![], vec![255]]);
}
