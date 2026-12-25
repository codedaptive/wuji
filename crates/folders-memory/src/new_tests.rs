// codechi:test zut
use crate::FoldersMemory;

#[test]
fn new() {
    let folders = FoldersMemory::new();
    assert!(folders.calls().is_empty());
    assert!(folders.lock().answers.is_empty());
}
