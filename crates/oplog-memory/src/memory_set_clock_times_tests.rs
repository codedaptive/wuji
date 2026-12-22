// codechi:test zut
use crate::Memory;
use std::path::Path;
use std::time::Duration;

#[test]
fn set_clock_times() {
    let memory = Memory::new(Path::new("repo/common"));
    memory.set_clock_times(20, Duration::from_secs(4));
    let clock = memory.store().clock;
    clock.sleep(Duration::from_nanos(10));
    assert_eq!(clock.unix_nanos(), 30);
    assert_eq!(clock.monotonic(), Duration::new(4, 10));
}
