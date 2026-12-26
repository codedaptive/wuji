// codechi:test zit
use crate::{json::check, support::{join_wait, release_held_lock, with_store, Fixture}};
use wuji_api::GitRepo;
use wuji_types::{LockName, LockRecord};

#[test]
fn restart_in_checkout_refuses_before_held_join_locks() {
    let f = Fixture::new();
    let path = f.root.join("checkout");
    check(f.command(f.git.repo(), &["--json", "--actor", "test", "folder", "new", path.to_str().unwrap(), "--parent", "main", "--branch", "work-x", "--paths", "src"]).output().unwrap(), "folder", 0, "made");
    join_wait(&f.common, 0);
    let holder = LockRecord { start: None, pid: std::process::id(), host: oplog_files::host_name().unwrap(), key: "restart-held".into(), since: 321 };
    let parent = with_store(&f.common, |store| oplog::acquire_lock_in(store, &LockName::Join("main".into()), &holder).unwrap());
    let zone = with_store(&f.common, |store| oplog::acquire_lock_in(store, &LockName::Join("core".into()), &holder).unwrap());
    let before = f.log();
    let report = check(f.command(&path, &["--json", "--actor", "test", "folder", "restart", "core", "--start", "main"]).output().unwrap(), "folder", 3, "refused");
    release_held_lock(&zone).unwrap();
    release_held_lock(&parent).unwrap();
    assert_eq!(report.strings("lines"), &[format!("{} is a Wuji checkout, which has no zone, request or attempt", path.display())]);
    assert_eq!(report.text("next"), "widen, narrow or remove it, or run its own verbs");
    assert_eq!(f.log(), before);
}
