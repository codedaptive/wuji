// codechi:test zut
use crate::{LandMemory, LandMemoryAnswer};
use std::panic::{catch_unwind, AssertUnwindSafe};

#[test]
fn lock() {
    let land = LandMemory::new();
    let poisoned = catch_unwind(AssertUnwindSafe(|| {
        let _held = land.lock();
        panic!("poisoned");
    }));
    assert!(poisoned.is_err());
    land.set_answer(LandMemoryAnswer::CheckHooksPath(Ok(())));
    assert_eq!(land.lock().answers.len(), 1);
}
