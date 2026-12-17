// codechi:test rit
//! Lock acquisition and stale takeover through the binary with only git on PATH.

use std::{fs, os::unix::fs::symlink, process::Command};

use crate::support::Fixture;

#[test]
fn fresh_land_lock_is_released_with_git_only_on_path() {
    let fixture = Fixture::new();
    let bin = fixture.root.join("git-only");
    fs::create_dir(&bin).unwrap();
    symlink(testkit::real_git(), bin.join("git")).unwrap();

    let output = fixture.command(&fixture.request, &["--actor", "lock-test", "guard", "status"])
        .env("PATH", &bin).output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(!fixture.common.join("wuji/locks/land.lock").exists());
    assert!(!fixture.common.join("wuji/locks/land.lock.takeover").exists());
}

#[test]
fn dead_same_host_land_lock_is_taken_over_with_git_only_on_path() {
    let fixture = Fixture::new();
    let bin = fixture.root.join("git-only");
    fs::create_dir(&bin).unwrap();
    symlink(testkit::real_git(), bin.join("git")).unwrap();
    let hostname = Command::new("/bin/hostname").output().unwrap();
    assert!(hostname.status.success());
    let host = std::str::from_utf8(&hostname.stdout).unwrap().trim();
    let mut dead = Command::new("/usr/bin/true").spawn().unwrap();
    let dead_pid = dead.id();
    assert!(dead.wait().unwrap().success());
    let lock = fixture.common.join("wuji/locks/land.lock");
    fs::create_dir_all(lock.parent().unwrap()).unwrap();
    let old_key = "dead-holder-key";
    fs::write(&lock, format!("pid={dead_pid}\nhost={host}\nkey={old_key}\nsince=1\n")).unwrap();
    let before = fixture.records().len();

    let child = fixture.command(&fixture.request, &["--actor", "lock-test", "guard", "status"])
        .env("PATH", &bin).spawn().unwrap();
    let new_pid = child.id();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let records = fixture.records();
    // A same-host takeover proves the new holder obtained this host even without hostname on PATH.
    let takeover = records[before..].iter().find(|record| record.kind == "lock-takeover")
        .expect("new lock-takeover op");
    assert_eq!(takeover.actor, format!("{new_pid}@{host}"));
    for value in [dead_pid.to_string(), host.to_string(), old_key.to_string()] {
        assert!(takeover.reason.contains(&value), "missing {value:?} in {:?}", takeover.reason);
    }
    assert!(!lock.exists());
    assert!(!fixture.common.join("wuji/locks/land.lock.takeover").exists());
}
