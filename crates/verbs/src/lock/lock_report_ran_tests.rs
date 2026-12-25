// codechi:test zut
use wuji_types::{LockError, LockRecord};

use super::lock_report_ran;

#[test]
fn lock_report_ran_cases() {
    let holder = LockRecord { start: None, pid: 17, host: "host".into(), key: "op1".into(), since: 42 };
    let held = LockError::Held { path: "land.lock".into(), holder: holder.clone(), removed_guards: vec![] };
    let takeover = LockError::TakeoverInProgress { path: "guard".into(), holder, removed_guards: vec![] };
    let contended = LockError::Contended { path: "land.lock".into(), removed_guards: vec![] };
    for (error, ran, expected) in [
        (&held, "", "the lock land.lock is held by pid 17 on host for op op1 since 42 (unix seconds)"),
        (
            &held,
            "; nothing ran",
            "the lock land.lock is held by pid 17 on host for op op1 since 42 (unix seconds); nothing ran",
        ),
        (
            &takeover,
            "",
            "a takeover of the lock is in progress: guard is held by pid 17 on host for op op1 since 42 (unix seconds)",
        ),
        (&contended, "", "the lock land.lock kept changing hands"),
    ] {
        assert_eq!(lock_report_ran("uninit", error, ran).lines, [expected], "{error:?}, ran={ran:?}");
    }
}
