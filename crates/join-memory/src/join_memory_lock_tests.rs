// codechi:test zut
use crate::test_git::test_git;
use crate::{JoinMemory, JoinMemoryAnswer};
use std::panic::{catch_unwind, AssertUnwindSafe};

#[test]
fn lock() {
    let git = test_git();
    let join = JoinMemory::new(&git);
    let poisoned = catch_unwind(AssertUnwindSafe(|| {
        let _held = join.lock();
        panic!("poisoned");
    }));
    assert!(poisoned.is_err());
    join.set_answer(JoinMemoryAnswer::ReadMarkedFiles(Ok(Vec::new())));
    assert_eq!(join.lock().answers.len(), 1);
}
