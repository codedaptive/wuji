use crate::contract::FoldersOwner;
use crate::FoldersOps;
use std::time::Duration;
use wuji_types::{FolderError, LockWait};

pub fn drop_attempts_refuses_a_bad_zone_name<O: FoldersOwner>(make: impl Fn() -> O) {
    let owner = make();
    let wait = LockWait { bound: Duration::ZERO, notify: &|_, _| {} };
    let result = owner.folders().drop_attempts_set_aside("..", "r1", &[], "tester", wait);
    match result {
        Err(FolderError::Plan(error)) => assert_eq!(error.reason, "zone name \"..\" starts with '.' or '-'"),
        other => panic!("expected Plan, got {other:?}"),
    }
}
