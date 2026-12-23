// codechi:test zut
use crate::Memory;
#[test]
fn new_is_empty() {
    let memory = Memory::new();
    assert!(memory.tree().is_empty());
    assert!(memory.calls().is_empty());
}
