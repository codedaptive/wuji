// codechi:test zut
use crate::test_git::test_git;
use crate::JoinMemory;

#[test]
fn new() {
    let git = test_git();
    let join = JoinMemory::new(&git);
    assert!(join.calls().is_empty());
    assert!(join.lock().answers.is_empty());
}
