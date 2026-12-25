// codechi:test zut
use wuji_types::ChangeIdError;
use oplog_memory::Memory;
use std::path::Path;

#[test]
fn new_change_id_in() {
    let memory = Memory::new(Path::new("repo"));
    memory.set_entropy(Ok(vec![0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef, 0xff, 0, 0, 0, 0, 0, 0, 0x5a]));
    assert_eq!(oplog::new_change_id_in(memory.store()).unwrap().as_str(), "zyxwvutsrqponmlkkkzzzzzzzzzzzzup");
    memory.set_entropy(Err(std::io::Error::other("entropy unavailable")));
    assert!(matches!(oplog::new_change_id_in(memory.store()), Err(ChangeIdError::Random { source })
        if source.to_string() == "entropy unavailable"));
}
