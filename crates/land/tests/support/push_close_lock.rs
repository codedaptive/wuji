use oplog::{acquire_lock, host_name, release_lock, KillPidProbe, LockName, LockRecord};
use std::{fs, os::unix::fs::PermissionsExt, path::Path, process::Command, sync::mpsc};

// The hook signals after the intent opens, then waits until the real oplog lock is held.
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
        let worker = scope.spawn(move || {
            assert_eq!(fs::read_to_string(&ready).unwrap(), "ready\n");
            let holder = LockRecord { start: None, pid: std::process::id(), host: host_name().unwrap(), key: "push-close-test".into(), since: 100 };
            let lock = acquire_lock(common, &LockName::Oplog, &holder, &KillPidProbe).unwrap();
            fs::write(&held, "held\n").unwrap();
            released.recv().unwrap();
            release_lock(&lock).unwrap();
        });
        let answer = work();
        release.send(()).unwrap();
        worker.join().unwrap();
        answer
    })
}
