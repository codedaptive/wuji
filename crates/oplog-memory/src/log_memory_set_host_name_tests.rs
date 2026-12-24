// codechi:test zut
use crate::{test_git::test_git, LogMemory};
use wuji_api::LogOps;

#[test]
fn set_host_name() {
    let git = test_git();
    let log = LogMemory::new(&git);
    assert_eq!(log.host_name().unwrap(), "memory", "default");
    log.set_host_name("build-host");
    assert_eq!(log.host_name().unwrap(), "build-host", "set host name");
}
