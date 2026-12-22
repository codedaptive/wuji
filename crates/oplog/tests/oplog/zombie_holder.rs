// codechi:test zit

use crate::support::Fixture;
use gitio::Git;
use oplog::{decode_lock_record, lock_path, with_lock, with_lock_waiting, KillPidProbe, LockName, PidProbe, PidState};
use std::time::Duration;
use testkit::test_child;

#[test]
#[ignore = "subprocess entry point, exits holding folders.lock"]
fn exit_holding_folders() {
    let repo = std::path::PathBuf::from(std::env::var_os("WUJI_TEST_LOCK_REPO").unwrap());
    with_lock(&Git::new(&repo), &repo.join(".git"), &LockName::Folders, "holder", &KillPidProbe,
        || -> Result<(), ()> { std::process::exit(0) }).unwrap();
}

#[test]
fn folders_waiter_reclaims_unreaped_child_within_one_second() {
    let f = Fixture::new();
    let path = lock_path(&f.common, &LockName::Folders).unwrap();
    let mut child = test_child("zombie_holder::exit_holding_folders").unwrap()
        .env("WUJI_TEST_LOCK_REPO", &f.repo.path).spawn().unwrap();
    let pid = child.id();
    let mut info = std::mem::MaybeUninit::<libc::siginfo_t>::uninit();
    // SAFETY: waitid receives writable siginfo storage and the pid of our child. WNOWAIT leaves it unreaped.
    let rc = unsafe { libc::waitid(libc::P_PID, pid, info.as_mut_ptr(), libc::WEXITED | libc::WNOWAIT) };
    assert_eq!(rc, 0, "waitid: {}", std::io::Error::last_os_error());
    let state = KillPidProbe.pid_state(pid);
    let previous = std::fs::read_to_string(&path);
    let result = with_lock_waiting(&f.git, &f.common, &LockName::Folders, "waiter", Duration::from_secs(1),
        &KillPidProbe, || std::fs::read_to_string(&path));
    assert!(child.wait().unwrap().success());
    assert_eq!(state, PidState::Zombie);
    let previous = decode_lock_record(&previous.unwrap()).unwrap();
    assert_eq!(previous.pid, pid);
    assert!(previous.start.is_some());
    let waiter = decode_lock_record(&result.unwrap()).unwrap();
    assert_eq!(waiter.key, "waiter");
    assert_eq!(KillPidProbe.pid_state(waiter.pid), PidState::Alive(Some(waiter.start.unwrap())));
    assert!(!path.exists());
}
