// codechi:test zit
mod support;
use support::Owner;

#[test]
fn at() {
    let owner = Owner::fresh();
    let store = owner.files.store();
    let root = owner.common.join("wuji");
    assert_eq!(store.log.path(), root.join("oplog.jsonl"));
    assert_eq!(store.locks.path("land.lock"), root.join("locks/land.lock"));
    assert!(!root.exists());
}

#[test]
fn store() {
    let owner = Owner::fresh();
    let first = owner.files.store();
    let second = owner.files.store();
    assert!(std::ptr::eq(first.log, second.log));
    assert!(std::ptr::eq(first.locks, second.locks));
    assert!(std::ptr::eq(first.process, second.process));
    assert!(std::ptr::eq(first.clock, second.clock));
    assert!(std::ptr::eq(first.pids, second.pids));
    assert!(std::ptr::eq(first.entropy, second.entropy));
    assert_eq!(first.process.pid(), std::process::id());
}

#[test]
fn of_lock() {
    let owner = Owner::fresh();
    let original = owner.files.store().locks;
    let path = owner.common.join("wuji/locks/land.lock");
    assert_eq!(original.path("land.lock"), path);
    assert!(original.publish("land.lock", "holder").unwrap());

    let files = oplog_files::Files::of_lock(&path);
    let locks = files.store().locks;
    assert_eq!(locks.path("land.lock"), path);
    assert_eq!(locks.read("land.lock").unwrap().as_deref(), Some("holder"));
    assert!(locks.remove("land.lock").unwrap());
    assert!(!path.exists());
    assert_eq!(files.store().log.path(), owner.files.store().log.path());
    assert_eq!(files.store().locks.path("land.lock"), owner.files.store().locks.path("land.lock"));

    let bare = std::path::Path::new("land.lock");
    assert_eq!(oplog_files::Files::of_lock(bare).store().locks.path("land.lock"), bare);
}
