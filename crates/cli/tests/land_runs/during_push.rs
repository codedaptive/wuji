use oplog::{acquire_lock_in, release_lock_in};
use oplog_files::{host_name, Files};
use std::{fs, os::unix::fs::PermissionsExt, path::Path, process::Command, sync::mpsc};
use wuji_types::{LockName, LockRecord};

use crate::support::with_store;

pub fn during_push<T>(repo: &Path, common: &Path, refuse: bool, work: impl FnOnce() -> T) -> T {
    let ready = repo.join("push-lock-ready");
    let held = repo.join("push-lock-held");
    assert!(Command::new("mkfifo").arg(&ready).arg(&held).status().unwrap().success());
    let hook = common.join("hooks/pre-push");
    let quote = |p: &Path| format!("'{}'", p.display().to_string().replace('\'', "'\\''"));
    fs::write(&hook, format!("#!/bin/sh\nprintf 'ready\\n' > {}\nread held < {}\nexit {}\n",
        quote(&ready), quote(&held), if refuse { 1 } else { 0 })).unwrap();
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
    std::thread::scope(|scope| {
        let (release, released) = mpsc::channel::<()>();
        let (started, was_started) = mpsc::channel::<()>();
        let ready_file = &ready;
        let held_file = &held;
        let worker = scope.spawn(move || {
            if fs::read_to_string(ready_file).unwrap() != "ready\n" { return; }
            started.send(()).unwrap();
            let holder = LockRecord { start: None, pid: std::process::id(), host: host_name().unwrap(), key: "push-close-test".into(), since: 100 };
            let lock = with_store(common, |store| acquire_lock_in(store, &LockName::Oplog, &holder)).unwrap();
            fs::write(held_file, "held\n").unwrap();
            released.recv().unwrap();
            release_lock_in(Files::of_lock(&lock.path).store(), &lock).unwrap();
        });
        let answer = work();
        if was_started.try_recv().is_err() { fs::write(&ready, "cancel\n").unwrap(); }
        let _ = release.send(());
        worker.join().unwrap();
        answer
    })
}
