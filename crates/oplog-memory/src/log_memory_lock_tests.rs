// codechi:test zut
use crate::{test_git::test_git, LogMemory};
use std::panic::{catch_unwind, AssertUnwindSafe};

#[test]
fn lock() {
    let git = test_git();
    let log = LogMemory::new(&git);
    let poisoned = catch_unwind(AssertUnwindSafe(|| {
        let _held = log.lock();
        panic!("poisoned");
    }));
    assert!(poisoned.is_err());
    assert_eq!(log.lock().seconds, 1_767_225_600);
}
