use crate::contract::FoldersOwner;
use crate::FoldersOps;
use std::path::Path;
use std::time::Duration;
use wuji_types::{FolderError, LockWait};

pub fn widen_refuses_a_path_outside_the_folder<O: FoldersOwner>(make: impl Fn() -> O) {
    let owner = make();
    let wait = LockWait { bound: Duration::ZERO, notify: &|_, _| {} };
    let result = owner.folders().widen_waiting(Path::new("no-such-folder"), &["../outside".to_string()], wait);
    match result {
        Err(FolderError::Plan(error)) => {
            assert_eq!(error.reason, "sparse path \"../outside\" has a \".\", \"..\" or empty component");
        }
        other => panic!("expected Plan, got {other:?}"),
    }
}
