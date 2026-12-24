// codechi:test zut
use crate::Memory;
use std::io::ErrorKind::*;
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn create_dir_all_blocked() {
    let m = Memory::new();
    m.write_whole(Path::new("/a"), b"").unwrap();
    assert_eq!(m.create_dir_all(Path::new("/a/b")).unwrap_err().kind(), NotADirectory);
}
