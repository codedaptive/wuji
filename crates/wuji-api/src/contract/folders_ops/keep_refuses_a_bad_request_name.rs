use crate::contract::FoldersOwner;
use crate::FoldersOps;
use std::time::Duration;
use wuji_types::{FolderError, LockWait};

pub fn keep_refuses_a_bad_request_name<O: FoldersOwner>(make: impl Fn() -> O) {
    let owner = make();
    let wait = LockWait { bound: Duration::ZERO, notify: &|_, _| {} };
    let result = owner.folders().keep_set_aside("api", "a/b", 1, &[], "tester", wait);
    match result {
        Err(FolderError::Plan(error)) => assert_eq!(
            error.reason,
            "request name \"a/b\" holds a character other than ASCII letters, digits, '-', '_' or '.'",
        ),
        other => panic!("expected Plan, got {other:?}"),
    }
}
