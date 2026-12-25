// codechi:test zut
use crate::{apply::write_error, oplog_lock::HELD, support::StandIns};
use oplog::{decode_lock_record, read_op_log_in, with_lock_in, with_lock_notifying_in, with_lock_waiting_in};
use wuji_types::{HeldLockError, LockError, LockName, OpPhase, OplogError, PidState};
use oplog_memory::Failure;
use std::time::Duration;

#[test]
fn work_observes_the_named_lock_and_success_or_work_error_always_releases_it() {
    for (fail, replaced) in [(false, false), (true, false), (false, true), (true, true)] {
        let f = StandIns::new();
        let result = with_lock_in(&f.git, f.memory.store(), &LockName::Land, "mine", || {
            let holder = decode_lock_record(&f.memory.lock_files()["land.lock"]).unwrap();
            assert_eq!(holder.key, "mine");
            if replaced { f.memory.set_lock_text("land.lock", HELD); }
            if fail { Err("work") } else { Ok(7) }
        });
        match (fail, replaced) {
            (true, _) => assert!(matches!(result, Err(HeldLockError::Work("work")))),
            (false, true) => assert!(matches!(result, Err(HeldLockError::Lock(LockError::NotOurs { .. })))),
            _ => assert_eq!(result.unwrap(), 7),
        }
        assert_eq!(f.memory.lock_files().contains_key("land.lock"), replaced);
        assert_eq!(f.memory.log_bytes(), None);
    }
}

#[test]
fn folders_waits_or_land_refuses_with_live_holder() {
    for (name, file, seconds) in [
        (LockName::Land, "land.lock", 0), (LockName::Rename, "rename.lock", 0),
        (LockName::Join("x".into()), "join-x.lock", 600), (LockName::Folders, "folders.lock", 120),
        (LockName::Folder("x".into()), "folder-x.lock", 120),
    ] {
        let f = StandIns::new();
        f.memory.set_lock_text(file, HELD);
        let store = f.memory.store();
        let result = with_lock_in(&f.git, store, &name, "mine", || -> Result<(), ()> { panic!() });
        assert!(matches!(result, Err(HeldLockError::Lock(LockError::Held { holder, .. })) if holder.key == "other"), "{file}");
        assert_eq!(store.clock.monotonic(), Duration::from_secs(seconds), "{file}");
        assert_eq!(f.memory.lock_files()[file], HELD);
    }
}

#[test]
fn explicit_wait() {
    for wait in [Duration::ZERO, Duration::from_millis(31)] {
        let f = StandIns::new();
        f.memory.set_lock_text("folders.lock", HELD);
        let store = f.memory.store();
        let result = with_lock_waiting_in(&f.git, store, &LockName::Folders, "mine", wait, || -> Result<(), ()> { panic!() });
        assert!(matches!(result, Err(HeldLockError::Lock(LockError::Held { .. }))));
        assert_eq!(store.clock.monotonic(), wait);
        assert_eq!(f.memory.lock_files()["folders.lock"], HELD);
    }
}

#[test]
fn notify() {
    for (wait, expected) in [(Duration::ZERO, None), (Duration::from_millis(61), Some((42, 7)))] {
        let f = StandIns::new();
        f.memory.set_lock_text("folders.lock", HELD);
        let mut seen = None;
        let result = with_lock_notifying_in(f.memory.store(), &LockName::Folders, "mine", wait,
            |holder| seen = Some((holder.pid, holder.since)), || -> Result<(), ()> { panic!() });
        assert!(matches!(result, Err(HeldLockError::Lock(LockError::Held { .. }))));
        assert_eq!(seen, expected);
    }
}

#[test]
fn folders_waits_for_live_holder_then_runs_and_releases() {
    let f = StandIns::new();
    let store = f.memory.store();
    f.memory.set_lock_text("folders.lock", HELD);
    let key = with_lock_notifying_in(store, &LockName::Folders, "mine", Duration::from_secs(1),
        |_| assert!(store.locks.remove("folders.lock").unwrap()),
        || Ok::<_, ()>(decode_lock_record(&f.memory.lock_files()["folders.lock"]).unwrap().key)).unwrap();
    assert_eq!(key, "mine");
    assert!(f.memory.lock_files().is_empty());
    assert!(store.clock.monotonic() > Duration::ZERO);
}

fn stale() -> StandIns {
    let f = StandIns::new();
    f.memory.set_host_name(Ok("box".into()));
    f.memory.set_pid_state(42, PidState::Dead);
    f.memory.set_lock_text("land.lock", HELD);
    f
}

#[test]
fn removed_guard_is_logged_before_takeover_and_work_when_the_acquire_wins() {
    let f = stale();
    f.memory.set_pid_state(43, PidState::Dead);
    f.memory.set_lock_text("land.lock.takeover", "pid=43\nhost=box\nkey=guard\nsince=8\n");
    let store = f.memory.store();
    let rows = with_lock_in(&f.git, store, &LockName::Land, "mine", || read_op_log_in(store)).unwrap().records;
    assert_eq!(rows.iter().map(|r| (r.kind.as_str(), r.phase)).collect::<Vec<_>>(), [
        ("takeover-guard-removal", OpPhase::Intent), ("takeover-guard-removal", OpPhase::Done),
        ("lock-takeover", OpPhase::Intent), ("lock-takeover", OpPhase::Done),
    ]);
    assert!(rows[1].reason.contains("43"));
    assert!(rows[3].reason.contains("other"));
    assert!(rows.iter().all(|r| r.moves.is_empty()));
    assert!(f.memory.lock_files().is_empty());
}

#[test]
fn logging_failure() {
    let f = stale();
    f.memory.fail_once(Failure::Append(write_error()));
    let result = with_lock_in(&f.git, f.memory.store(), &LockName::Land, "mine", || -> Result<(), ()> { panic!() });
    assert!(matches!(result, Err(HeldLockError::Oplog(OplogError::Io { .. }))));
    assert!(f.memory.lock_files().is_empty());
}
