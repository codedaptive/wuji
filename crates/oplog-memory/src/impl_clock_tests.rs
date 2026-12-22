// codechi:test zut
use crate::Memory;
use std::path::Path;
use std::time::Duration;

#[test]
fn sleep() {
    let memory = Memory::new(Path::new("repo/common"));
    let clock = memory.store().clock;
    clock.sleep(Duration::new(2, 17));
    clock.sleep(Duration::from_nanos(3));
    assert_eq!(clock.monotonic(), Duration::new(2, 20));
    assert_eq!(clock.unix_nanos(), 1_767_225_602_000_000_020);
}
