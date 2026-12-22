// codechi:test zit
#![cfg(any(target_os = "macos", target_os = "linux"))]
mod support;
use support::Owner;
use wuji_types::PidState;

#[test]
fn unreaped_child_is_a_zombie() {
    let owner = Owner::fresh();
    let mut child = std::process::Command::new("/bin/sh").args(["-c", "exit 0"]).spawn().unwrap();
    let pid = child.id();
    let mut info = std::mem::MaybeUninit::<libc::siginfo_t>::uninit();
    // SAFETY: waitid receives writable siginfo storage and the pid of our child. WNOWAIT leaves it unreaped.
    let rc = unsafe { libc::waitid(libc::P_PID, pid, info.as_mut_ptr(), libc::WEXITED | libc::WNOWAIT) };
    let state = owner.files.store().pids.pid_state(pid);
    assert!(child.wait().unwrap().success());
    assert_eq!(rc, 0);
    assert_eq!(state, PidState::Zombie);
}
