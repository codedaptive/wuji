// codechi:test zut
use crate::Memory;
use std::path::Path;

#[test]
fn path() {
    let memory = Memory::new(Path::new("repo/common"));
    assert_eq!(
        memory.store().locks.path("zone.lock"),
        Path::new("repo/common/wuji/locks/zone.lock")
    );
}
