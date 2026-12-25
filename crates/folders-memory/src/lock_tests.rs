// codechi:test zut
use crate::{FoldersMemory, FoldersMemoryAnswer};
use std::panic::{catch_unwind, AssertUnwindSafe};

#[test]
fn lock() {
    let folders = FoldersMemory::new();
    let poisoned = catch_unwind(AssertUnwindSafe(|| {
        let _held = folders.lock();
        panic!("poisoned");
    }));
    assert!(poisoned.is_err());
    folders.set_answer(FoldersMemoryAnswer::FinishSetAside(Vec::new()));
    assert_eq!(folders.lock().answers.len(), 1);
}
