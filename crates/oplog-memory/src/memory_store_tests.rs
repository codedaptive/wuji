// codechi:test zut
use crate::Memory;
use std::path::Path;
use std::time::Duration;

#[test]
fn store() {
    let memory = Memory::new(Path::new("repo/common"));
    let a = memory.store();
    let b = memory.store();
    a.log.append(b"first").unwrap();
    assert_eq!(b.log.read().unwrap().unwrap(), b"first\n");
    a.locks.publish("x", "held").unwrap();
    assert_eq!(b.locks.read("x").unwrap().as_deref(), Some("held"));
    memory.set_pid(55);
    assert_eq!(a.process.pid(), 55);
    assert!(b.pids.pid_alive(55));
    a.clock.sleep(Duration::from_secs(9));
    assert_eq!(b.clock.monotonic(), Duration::from_secs(9));
    let mut first = [0; 16];
    let mut second = [0; 16];
    a.entropy.fill(&mut first).unwrap();
    b.entropy.fill(&mut second).unwrap();
    assert_ne!(first, second);
}
