// codechi:test zit
use crate::support::{live_holder, Fixture};
use oplog::{host_name, with_lock_waiting, HeldLockError, KillPidProbe, LockError, LockName, LockRecord};
use std::{cell::Cell, fs, path::{Path, PathBuf}, time::Duration};

#[test]
fn live_predecessor_blocks_then_stale_ticket_is_removed() {
    let f = Fixture::new();
    let child = live_holder();
    let holder = record(child.pid(), "first-waiter");
    let lock = f.common.join("wuji/locks/folders.lock");
    let ticket = f.common.join("wuji/locks/folders.lock.wait-1-00000000000000000000000000000001");
    put(&ticket, &holder);
    let ran = Cell::new(false);
    let result = with_lock_waiting(&f.git, &f.common, &LockName::Folders, "second-waiter", Duration::from_millis(100), &KillPidProbe, || {
        ran.set(true);
        Ok::<_, ()>(())
    });
    match result {
        Err(HeldLockError::Lock(LockError::Held { path, holder: actual, .. })) => {
            assert_eq!(path, lock);
            assert_eq!(actual, holder);
        }
        other => panic!("expected queued holder, got {other:?}"),
    }
    assert!(!ran.get());
    assert!(!lock.exists());
    assert_eq!(tickets(&lock), vec![ticket]);
    assert!(child.release().success());
    let result = with_lock_waiting(&f.git, &f.common, &LockName::Folders, "second-waiter", Duration::from_millis(100), &KillPidProbe, || {
        ran.set(true);
        Ok::<_, ()>("acquired")
    });
    assert_eq!(result.unwrap(), "acquired");
    assert!(ran.get());
    assert!(!lock.exists());
    assert!(tickets(&lock).is_empty());
}

#[test]
fn live_lock_holder_is_reported_without_mutation() {
    let f = Fixture::new();
    let child = live_holder();
    let holder = record(child.pid(), "lock-holder");
    let lock = f.common.join("wuji/locks/folders.lock");
    put(&lock, &holder);
    let bytes = fs::read(&lock).unwrap();
    let ran = Cell::new(false);
    let result = with_lock_waiting(&f.git, &f.common, &LockName::Folders, "waiter", Duration::from_millis(100), &KillPidProbe, || {
        ran.set(true);
        Ok::<_, ()>(())
    });
    match result {
        Err(HeldLockError::Lock(LockError::Held { path, holder: actual, .. })) => {
            assert_eq!(path, lock);
            assert_eq!(actual, holder);
        }
        other => panic!("expected held lock, got {other:?}"),
    }
    assert!(!ran.get());
    assert_eq!(fs::read(&lock).unwrap(), bytes);
    assert!(tickets(&lock).is_empty());
    assert!(child.release().success());
}

#[test]
fn empty_queue_runs_work_and_cleans_up() {
    let f = Fixture::new();
    let lock = f.common.join("wuji/locks/folders.lock");
    let ran = Cell::new(false);
    let result = with_lock_waiting(&f.git, &f.common, &LockName::Folders, "waiter", Duration::from_millis(100), &KillPidProbe, || {
        ran.set(true);
        Ok::<_, ()>("work value")
    });
    assert_eq!(result.unwrap(), "work value");
    assert!(ran.get());
    assert!(!lock.exists());
    assert!(tickets(&lock).is_empty());
}

fn record(pid: u32, key: &str) -> LockRecord {
    LockRecord { start: None, pid, host: host_name().unwrap(), key: key.into(), since: 100 }
}

fn put(path: &Path, record: &LockRecord) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, format!("pid={}\nhost={}\nkey={}\nsince={}\n", record.pid, record.host, record.key, record.since)).unwrap();
}

fn tickets(lock: &Path) -> Vec<PathBuf> {
    let mut found: Vec<_> = fs::read_dir(lock.parent().unwrap()).unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.file_name().unwrap().to_string_lossy().starts_with("folders.lock.wait-"))
        .collect();
    found.sort();
    found
}
