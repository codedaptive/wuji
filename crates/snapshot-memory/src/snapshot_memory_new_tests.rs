// codechi:test zut
use crate::SnapshotMemory;

#[test]
fn new() {
    let snapshot = SnapshotMemory::new();
    assert!(snapshot.calls().is_empty());
    assert!(snapshot.answers.borrow().is_empty());
}
