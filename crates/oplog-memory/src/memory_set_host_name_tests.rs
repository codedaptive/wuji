// codechi:test zut
use crate::Memory;
use std::path::Path;
use wuji_types::LockError;

#[test]
fn set_host_name() {
    let memory = Memory::new(Path::new("repo/common"));
    let process = memory.store().process;
    memory.set_host_name(Ok("host.local".into()));
    assert_eq!(process.host_name().unwrap(), "host.local");
    for host in [Ok(""), Ok("two words"), Ok("a\0b"), Err("missing")] {
        memory.set_host_name(host.map(String::from).map_err(String::from));
        assert!(matches!(process.host_name(), Err(LockError::HostUnknown(_))), "{host:?}");
    }
}
