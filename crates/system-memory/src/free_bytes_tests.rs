// codechi:test zut
use crate::Memory;
use std::io::ErrorKind::*;
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn free_bytes_errors() {
    for (path, error) in [("/missing", NotFound), ("/a\0b", InvalidInput)] {
        assert_eq!(Memory::new().free_bytes(Path::new(path)).unwrap_err().kind(), error);
    }
}
