use crate::{test_git::test_git, LogMemory};
use std::path::Path;
use std::time::Duration;
use wuji_api::LogOps;
use wuji_types::{HeldLockError, LockError, LockName};

fn check_held(name: LockName, wait: Duration, file: &str, expected: &[&str]) {
    let git = test_git();
    let log = LogMemory::new(&git);
    let mut notified = Vec::new();
    let result = log.with_lock_waiting(&name, "first", Duration::ZERO, || {
        let busy = log.with_lock_notifying(&name, "second", wait,
            |holder| notified.push(holder.key.clone()), || -> Result<(), ()> { panic!() });
        let Err(HeldLockError::Lock(LockError::Held { path, holder, removed_guards })) = busy else {
            panic!("expected a held lock");
        };
        assert_eq!(path, Path::new(file));
        assert_eq!(holder.key, "first");
        assert!(removed_guards.is_empty());
        Err::<(), _>(17)
    });
    assert_eq!(notified, expected);
    assert!(matches!(result, Err(HeldLockError::Work(17))));
    assert!(log.with_lock_waiting(&name, "third", Duration::ZERO, || Ok::<_, ()>(())).is_ok());
}

#[test]
fn with_lock_notifying() {
    check_held(LockName::Oplog, Duration::ZERO, "oplog.lock", &["first"]);
}

#[test]
fn folders_zero_wait_does_not_notify() {
    check_held(LockName::Folders, Duration::ZERO, "folders.lock", &[]);
}

#[test]
fn folders_positive_wait_notifies() {
    check_held(LockName::Folders, Duration::from_secs(60), "folders.lock", &["first"]);
}

#[test]
fn join_positive_wait_notifies() {
    check_held(LockName::Join("z".into()), Duration::from_secs(60), "join-z.lock", &["first"]);
}

#[test]
fn folder_positive_wait_notifies() {
    check_held(LockName::Folder("f".into()), Duration::from_secs(60), "folder-f.lock", &["first"]);
}

#[test]
fn land_does_not_notify_and_names_its_file() {
    check_held(LockName::Land, Duration::from_secs(60), "land.lock", &[]);
}

#[test]
fn bad_folder_id_is_bad_name() {
    let git = test_git();
    let log = LogMemory::new(&git);
    let result = log.with_lock_notifying(&LockName::Folder("a/b".into()), "first",
        Duration::from_secs(60), |_| panic!(), || -> Result<(), ()> { panic!() });
    assert!(matches!(result, Err(HeldLockError::Lock(LockError::BadName(id))) if id == "a/b"));
}
