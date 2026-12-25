use crate::{test_git::test_git, LogMemory};
use std::path::Path;
use std::time::Duration;
use wuji_api::LogOps;
use wuji_types::{HeldLockError, LockError, LockName, LockRecord};

macro_rules! cases {
    ($run:ident { $($name:ident => ($($arg:expr),*)),* $(,)? }) => {
        $(#[test] fn $name() { $run($($arg),*); })*
    };
}

fn other_holder() -> Option<LockRecord> {
    Some(LockRecord { pid: 42, host: "other".into(), key: "busy".into(), since: 7, start: None })
}

fn named_release(case: &str, holder: Option<LockRecord>, work: Result<i32, i32>) {
    let git = test_git();
    let log = LogMemory::new(&git);
    log.fail_release_once(LockName::Oplog, LockError::NotOurs {
        path: "oplog.lock".into(), holder: holder.clone(),
    });
    let mut ran = false;
    let result = log.with_lock_notifying(&LockName::Oplog, "first", Duration::ZERO, |_| {}, || {
        ran = true;
        work
    });
    assert!(ran, "{case}: first work did not run");
    match case {
        "work_ok" => assert!(matches!(result,
            Err(HeldLockError::Lock(LockError::NotOurs { path, holder: Some(h) }))
                if path == Path::new("oplog.lock") && h.key == "busy")),
        "work_err" | "work_err_gone" => assert!(matches!(result, Err(HeldLockError::Work(17)))),
        "file_gone" => assert!(matches!(result,
            Err(HeldLockError::Lock(LockError::NotOurs { path, holder: None }))
                if path == Path::new("oplog.lock"))),
        _ => unreachable!(),
    }
    let mut second_ran = false;
    let second = log.with_lock_notifying(&LockName::Oplog, "second", Duration::ZERO, |_| {}, || {
        second_ran = true;
        Ok::<_, i32>(3)
    });
    if holder.is_some() {
        assert!(matches!(second, Err(HeldLockError::Lock(LockError::Held { holder, .. }))
            if holder.key == "first"), "{case}: lock was not held by first");
        assert!(!second_ran, "{case}: second work ran");
    } else {
        assert!(matches!(second, Ok(3)), "{case}: lock was not freed or fault was not consumed");
        assert!(second_ran, "{case}: second work did not run");
    }
}

cases! { named_release {
    work_ok => ("work_ok", other_holder(), Ok(5)),
    work_err => ("work_err", other_holder(), Err(17)),
    file_gone => ("file_gone", None, Ok(5)),
    work_err_gone => ("work_err_gone", None, Err(17)),
} }

fn other_lock(nested: bool) {
    let git = test_git();
    let log = LogMemory::new(&git);
    log.fail_release_once(LockName::Oplog, LockError::NotOurs {
        path: "oplog.lock".into(), holder: None,
    });
    let mut land_ran = false;
    let mut oplog_ran = false;
    let mut land = || log.with_lock_notifying(&LockName::Land, "land", Duration::ZERO, |_| {}, || {
        land_ran = true;
        Ok::<_, i32>(3)
    });
    if !nested {
        assert!(matches!(land(), Ok(3)));
    }
    let result = log.with_lock_notifying(&LockName::Oplog, "oplog", Duration::ZERO, |_| {}, || {
        oplog_ran = true;
        if nested {
            assert!(matches!(land(), Ok(3)));
        }
        Ok::<_, i32>(5)
    });
    assert!(land_ran);
    assert!(oplog_ran);
    assert!(matches!(result, Err(HeldLockError::Lock(LockError::NotOurs { path, holder: None }))
        if path == Path::new("oplog.lock")));
}

cases! { other_lock {
    other_lock_flat => (false),
    other_lock_nested => (true),
} }

#[test]
fn fault_spent_before_another_lock() {
    let git = test_git();
    let log = LogMemory::new(&git);
    log.fail_release_once(LockName::Oplog, LockError::NotOurs {
        path: "oplog.lock".into(), holder: None,
    });
    let oplog = log.with_lock_notifying(&LockName::Oplog, "oplog", Duration::ZERO, |_| {}, || Ok::<_, i32>(5));
    assert!(matches!(oplog, Err(HeldLockError::Lock(LockError::NotOurs { path, holder: None }))
        if path == Path::new("oplog.lock")));
    let land = log.with_lock_notifying(&LockName::Land, "land", Duration::ZERO, |_| {}, || Ok::<_, i32>(3));
    assert!(matches!(land, Ok(3)));
    let mut ran = false;
    let again = log.with_lock_notifying(&LockName::Oplog, "again", Duration::ZERO, |_| {}, || {
        ran = true;
        Ok::<_, i32>(4)
    });
    assert!(matches!(again, Ok(4)));
    assert!(ran);
}

#[test]
fn faults_for_two_locks() {
    let git = test_git();
    let log = LogMemory::new(&git);
    log.fail_release_once(LockName::Oplog, LockError::NotOurs {
        path: "oplog.lock".into(), holder: None,
    });
    log.fail_release_once(LockName::Land, LockError::NotOurs {
        path: "land.lock".into(), holder: None,
    });
    let oplog = log.with_lock_notifying(&LockName::Oplog, "oplog", Duration::ZERO, |_| {}, || Ok::<_, i32>(1));
    let land = log.with_lock_notifying(&LockName::Land, "land", Duration::ZERO, |_| {}, || Ok::<_, i32>(2));
    assert!(matches!(oplog, Err(HeldLockError::Lock(LockError::NotOurs { path, holder: None }))
        if path == Path::new("oplog.lock")));
    assert!(matches!(land, Err(HeldLockError::Lock(LockError::NotOurs { path, holder: None }))
        if path == Path::new("land.lock")));
}

#[test]
fn fault_for_same_lock_is_replaced() {
    let git = test_git();
    let log = LogMemory::new(&git);
    log.fail_release_once(LockName::Oplog, LockError::NotOurs {
        path: "first.lock".into(), holder: None,
    });
    log.fail_release_once(LockName::Oplog, LockError::NotOurs {
        path: "second.lock".into(), holder: None,
    });
    let first = log.with_lock_notifying(&LockName::Oplog, "first", Duration::ZERO, |_| {}, || Ok::<_, i32>(1));
    assert!(matches!(first, Err(HeldLockError::Lock(LockError::NotOurs { path, holder: None }))
        if path == Path::new("second.lock")));
    let second = log.with_lock_notifying(&LockName::Oplog, "second", Duration::ZERO, |_| {}, || Ok::<_, i32>(2));
    assert!(matches!(second, Ok(2)));
}
