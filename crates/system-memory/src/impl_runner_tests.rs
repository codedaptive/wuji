// codechi:test zut
use crate::Memory;
use std::path::Path;
use std::time::Duration;
use wuji_api::Runner;
#[test]
fn run_unset_program() {
    let result = Memory::new().run(Path::new("/missing"), &[], Path::new("/"), Duration::ZERO);
    assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::NotFound);
}
