use gitio::Git;
use oplog::{acquire_lock, host_name, AcquiredLock, KillPidProbe, LockName, LockRecord};
use std::process::Command;

pub fn hold_origin_land(origin: &Git) -> (AcquiredLock, LockRecord) {
    let output = Command::new("ps").args(["-o", "ppid=", "-p", &std::process::id().to_string()]).output().unwrap();
    assert!(output.status.success());
    let parent = std::str::from_utf8(&output.stdout).unwrap().trim().parse().unwrap();
    let holder = LockRecord { pid: parent, host: host_name().unwrap(), key: "origin-held-test".into(), since: 100, start: None };
    let lock = acquire_lock(&origin.common_dir().unwrap(), &LockName::Land, &holder, &KillPidProbe).unwrap();
    (lock, holder)
}
