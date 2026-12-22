// codechi:test zit
mod support;
use support::Owner;
use std::process::Command;
use wuji_types::PidState;

#[test]
fn pid_probe_and_host_name_answer_from_the_system() {
    let owner = Owner::fresh();
    let store = owner.files.store();
    assert!(store.pids.pid_alive(0));
    #[cfg(unix)]
    let program = "/bin/hostname";
    #[cfg(windows)]
    let program = std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32/hostname.exe");
    let child = Command::new(program).stdout(std::process::Stdio::piped()).spawn().unwrap();
    let pid = child.id();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert_eq!(store.pids.pid_state(pid), PidState::Dead);
    assert!(!store.pids.pid_alive(pid));
    let expected = std::str::from_utf8(&output.stdout).unwrap().trim();
    assert_eq!(oplog_files::host_name().unwrap(), expected);
    assert_eq!(store.process.host_name().unwrap(), expected);
}

#[test]
fn a_live_child_is_alive_until_it_is_reaped() {
    let owner = Owner::fresh();
    let store = owner.files.store();
    #[cfg(unix)]
    let mut command = Command::new("/bin/cat");
    #[cfg(windows)]
    let mut command = {
        let program = std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32/findstr.exe");
        let mut command = Command::new(program);
        command.arg(".");
        command
    };
    let mut child = command.stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::null()).spawn().unwrap();
    let pid = child.id();
    assert!(matches!(store.pids.pid_state(pid), PidState::Alive(_)));
    assert!(store.pids.pid_alive(pid));
    drop(child.stdin.take());
    child.wait().unwrap();
    assert_eq!(store.pids.pid_state(pid), PidState::Dead);
    assert!(!store.pids.pid_alive(pid));
}
