// codechi:test zut
use crate::LandMemory;

#[test]
fn new() {
    let land = LandMemory::new();
    assert!(land.calls().is_empty());
    assert!(land.lock().answers.is_empty());
}
