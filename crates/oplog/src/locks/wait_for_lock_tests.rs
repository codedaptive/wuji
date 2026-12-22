// codechi:test zut
use super::record_for_tests::record_for_tests as record;
use super::wait_for_lock::wait_for_lock;
use super::{AcquiredLock, LockError, LockName};
use std::cell::Cell;
use std::time::Duration;

#[test]
fn one_notice_and_a_clipped_last_sleep_return_the_last_holder_at_the_bound() {
    for name in [LockName::Join("a".into()), LockName::Folders, LockName::Folder("wo-1".into())] {
        let clock = Cell::new(Duration::ZERO);
        let mut notices = vec![];
        let mut attempts = 0;
        let bound = Duration::from_millis(47);
        let result = wait_for_lock(
            &name,
            bound,
            |h| notices.push(h.pid),
            || {
                attempts += 1;
                Err(LockError::Held {
                    path: "a.lock".into(),
                    holder: record(10 + attempts),
                    removed_guards: vec![],
                })
            },
            || clock.get(),
            |d| clock.set(clock.get() + d),
        );
        assert_eq!(clock.get(), bound);
        assert_eq!(notices, [11]);
        assert_eq!(attempts, 3);
        assert!(matches!(result, Err(LockError::Held {holder, ..}) if holder == record(13)));
    }
}

#[test]
fn takeover_on_the_first_attempt_neither_sleeps_nor_announces_a_wait() {
    let won = AcquiredLock {
        path: "join-a.lock".into(),
        record: record(6),
        took_over: Some(record(2)),
        removed_guards: vec![],
    };
    let result = wait_for_lock(
        &LockName::Join("a".into()),
        Duration::ZERO,
        |_| panic!("notice"),
        || Ok(won.clone()),
        || Duration::ZERO,
        |_| panic!("sleep"),
    );
    assert_eq!(result.unwrap(), won);
}
