// codechi:test zit
use crate::{json::{check, read_allowing_stderr}, need_fixture::Need, observe::before};
use wuji_api::LogOps;
use std::{fs, thread, time::Duration};
use wuji_types::LockName;

#[test]
fn need_obeys_folders_wait_bound_on_child_binary() {
    for (bound, exit, outcome) in [("0", 4, "busy"), ("30", 0, "needed")] {
        let n = Need::new();
        crate::support::with_op_log(&n.f.git, &n.f.common, |log| log.recover()).unwrap();
        let old = before(&n.f, &n.folder);
        let holder = wuji_types::LockRecord {
            start: None,
            pid: std::process::id(), host: oplog_files::host_name().unwrap(),
            key: "held-for-need-wait".into(), since: 1700000000,
        };
        let files = oplog_files::Files::at(&n.f.common);
        let held = oplog::acquire_lock_in(files.store(), &LockName::Folders, &holder).unwrap();
        let mut command = n.f.command(&n.folder, &["--json", "need", "sub"]);
        command.env("WUJI_FOLDERS_WAIT_SECS", bound);
        let output = if exit == 4 {
            let output = command.output().unwrap();
            oplog::release_lock_in(oplog_files::Files::of_lock(&held.path).store(), &held).unwrap();
            output
        } else {
            let release = thread::spawn(move || {
                thread::sleep(Duration::from_secs(2));
                oplog::release_lock_in(oplog_files::Files::of_lock(&held.path).store(), &held).unwrap();
            });
            let output = command.output().unwrap();
            release.join().unwrap();
            output
        };
        let report = if bound == "0" {
            check(output, "need", exit, outcome)
        } else {
            let stderr = output.stderr.clone();
            assert_eq!(
                stderr,
                format!("waiting for folders held by pid {} on {} for op held-for-need-wait since 1700000000 (unix seconds)\n", holder.pid, holder.host).as_bytes(),
            );
            let report = read_allowing_stderr(output, "need", exit);
            assert_eq!(report.text("outcome"), outcome);
            report
        };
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
