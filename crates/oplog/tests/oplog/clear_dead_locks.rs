// codechi:test zit
use oplog::{acquire_lock, clear_dead_locks, host_name, release_lock, PidProbe};
use wuji_types::{LockError, LockName, LockRecord};
use std::path::PathBuf;

struct TempCommon(PathBuf);

impl Drop for TempCommon {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}

struct Pids;

impl PidProbe for Pids {
    fn pid_alive(&self, pid: u32) -> bool {
        pid != 7
    }
}

#[test]
fn clear_dead_locks_with_no_locks_folder_returns_empty_without_creating_it() {
    let path = std::env::temp_dir().join(format!("oplog-clear-dead-locks-no-folder-{}", std::process::id()));
    std::fs::create_dir(&path).unwrap();
    let common = TempCommon(path);
    let locks = common.0.join("wuji").join("locks");

    assert!(!locks.exists());
    assert_eq!(clear_dead_locks(&common.0, &[], &Pids).unwrap(), Vec::<String>::new());
    assert!(!locks.exists());
}

#[test]
fn clear_dead_locks_refuses_a_live_holder_before_removing_any_dead_lock() {
    let path = std::env::temp_dir().join(format!("oplog-clear-dead-locks-{}", std::process::id()));
    std::fs::create_dir(&path).unwrap();
    let common = TempCommon(path);
    let host = host_name().unwrap();
    let dead = LockRecord { pid: 7, host: host.clone(), key: "dead".into(), since: 1, start: None };
    let live = LockRecord { pid: 8, host, key: "live".into(), since: 2, start: None };
    let dead_lock = acquire_lock(&common.0, &LockName::Folders, &dead, &Pids).unwrap();
    let live_lock = acquire_lock(&common.0, &LockName::Land, &live, &Pids).unwrap();

    let result = clear_dead_locks(&common.0, &[], &Pids);
    assert!(matches!(result, Err(LockError::Held { path, holder, .. }) if path == live_lock.path && holder == live));
    assert!(dead_lock.path.is_file());
    assert!(live_lock.path.is_file());

    release_lock(&live_lock).unwrap();
    assert_eq!(clear_dead_locks(&common.0, &[], &Pids).unwrap(), vec!["folders.lock".to_string()]);
    assert!(!dead_lock.path.exists());
}
