use crate::{test_git::test_git, LogMemory};
use std::path::Path;
use std::time::Duration;
use wuji_api::LogOps;
use wuji_types::{HeldLockError, LockError, LockName, LockRecord};

fn other_holder() -> Option<LockRecord> {
    Some(LockRecord { pid: 42, host: "other".into(), key: "busy".into(), since: 7, start: None })
}

#[test]
fn fail_release_once() {
    for (case, holder, work_result) in [
        ("work_ok", other_holder(), Ok(5)),
        ("work_err", other_holder(), Err(17)),
        ("file_gone", None, Ok(5)),
    ] {
        let git = test_git();
        let log = LogMemory::new(&git);
        log.fail_release_once(LockError::NotOurs { path: "oplog.lock".into(), holder: holder.clone() });
        let mut ran = false;
        let result = log.with_lock_notifying(&LockName::Oplog, "first", Duration::ZERO, |_| {}, || {
            ran = true;
            work_result
        });
        assert!(ran, "{case}: first work did not run");
        match case {
            "work_ok" => assert!(matches!(&result,
                Err(HeldLockError::Lock(LockError::NotOurs { path, holder: Some(h) }))
                    if path == Path::new("oplog.lock") && h.key == "busy"),
                "{case}: wrong first result"),
            "work_err" => assert!(matches!(result, Err(HeldLockError::Work(17))),
                "{case}: wrong first result"),
            "file_gone" => assert!(matches!(result,
                Err(HeldLockError::Lock(LockError::NotOurs { holder: None, .. }))),
                "{case}: wrong first result"),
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
            assert!(matches!(second, Ok(3)), "{case}: lock was not freed");
        }

        let third = log.with_lock_notifying(&LockName::Land, "third", Duration::ZERO, |_| {}, || {
            Ok::<_, i32>(9)
        });
        assert!(matches!(third, Ok(9)), "{case}: fault was not consumed");
    }
}
