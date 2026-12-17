//! need under a held folders lock: the child binary waits on a real clock, up to WUJI_FOLDERS_WAIT_SECS.
use crate::{json::check, need_fixture::Need, observe::before};
use oplog::{KillPidProbe, LockName};
use std::{fs, thread, time::Duration};

#[test]
fn need_obeys_folders_wait_bound_on_child_binary() {
    for (bound, exit, outcome) in [("0", 4, "busy"), ("30", 0, "needed")] {
        let n = Need::new(); oplog::recover(&n.f.git, &n.f.common).unwrap();
        let old = before(&n.f, &n.folder);
        let holder = oplog::LockRecord {
            start: None,
            pid: std::process::id(), host: oplog::host_name().unwrap(),
            key: "held-for-need-wait".into(), since: 1700000000,
        };
        let held = oplog::acquire_lock(&n.f.common, &LockName::Folders, &holder, &KillPidProbe).unwrap();
        let mut command = n.f.command(&n.folder, &["--json", "need", "sub"]);
        command.env("WUJI_FOLDERS_WAIT_SECS", bound);
        // Bound 0: the lock is held for the child's whole run, so "busy" does not depend on timing.
        // Bound 30: a thread releases the lock after 2 s, inside the bound, so the child waits and then needs.
        let output = if exit == 4 {
            let output = command.output().unwrap();
            oplog::release_lock(&held).unwrap();
            output
        } else {
            let release = thread::spawn(move || {
                thread::sleep(Duration::from_secs(2));
                oplog::release_lock(&held).unwrap();
            });
            let output = command.output().unwrap();
            release.join().unwrap();
            output
        };
        let report = check(output, "need", exit, outcome);
        if exit == 4 {
            assert!(report.lines().contains(&holder.key));
            assert!(report.lines().contains(&holder.pid.to_string()));
            assert_eq!(before(&n.f, &n.folder), old);
            assert!(!n.folder.join("sub/keep").exists());
            assert!(!n.f.lock_path().exists());
        } else {
            assert_eq!(n.paths(), vec!["sub"]);
            assert_eq!(fs::read(n.folder.join("sub/keep")).unwrap(), b"keep\n");
        }
    }
}
