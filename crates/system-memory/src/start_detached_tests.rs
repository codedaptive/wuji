// codechi:test zut
use crate::{Memory, Method};
use std::io::ErrorKind;
use std::path::Path;
use wuji_api::Runner;

#[test]
fn start_detached_checks_once_and_needs_no_answer() {
    let m = Memory::new();
    m.fail_once(Method::StartDetached, ErrorKind::PermissionDenied.into());
    for expected in [Err(ErrorKind::PermissionDenied), Ok(())] {
        let result = m.start_detached(Path::new("/unset"), &[], Path::new("/dir"));
        assert_eq!(result.map_err(|e| e.kind()), expected);
    }
}
