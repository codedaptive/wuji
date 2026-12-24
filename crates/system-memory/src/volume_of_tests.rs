// codechi:test zut
use crate::Memory;
use std::io::ErrorKind::*;
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn volume_of_missing() {
    assert_eq!(Memory::new().volume_of(Path::new("/missing")).unwrap_err().kind(), NotFound);
}
