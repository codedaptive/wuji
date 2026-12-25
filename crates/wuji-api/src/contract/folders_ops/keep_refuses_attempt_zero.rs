use crate::contract::FoldersOwner;
use crate::FoldersOps;
use std::time::Duration;
use wuji_types::{FolderError, LockWait};

pub fn keep_refuses_attempt_zero<O: FoldersOwner>(make: impl Fn() -> O) {
    let owner = make();
    let wait = LockWait { bound: Duration::ZERO, notify: &|_, _| {} };
    let result = owner.folders().keep_set_aside("api", "r1", 0, &[], "tester", wait);
    match result {
        Err(FolderError::Plan(error)) => assert_eq!(error.reason, "attempt number 0; attempts are numbered from 1"),
        other => panic!("expected Plan, got {other:?}"),
    }
}
