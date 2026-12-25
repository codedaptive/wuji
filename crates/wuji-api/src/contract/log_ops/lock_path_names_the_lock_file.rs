use crate::contract::LogOwner;
use crate::LogOps;
use std::ffi::OsStr;
use wuji_types::{LockError, LockName};

pub fn lock_path_names_the_lock_file<O: LogOwner>(make: impl Fn() -> O) {
    let owner = make();
    let log = owner.log();
    for (name, file) in [(LockName::Land, "land.lock"), (LockName::Join("gitio".into()), "join-gitio.lock")] {
        assert_eq!(log.lock_path(&name).unwrap().file_name(), Some(OsStr::new(file)));
    }
    let refused = log.lock_path(&LockName::Join("a/b".into()));
    assert!(matches!(refused, Err(LockError::BadName(bad)) if bad == "a/b"));
}
