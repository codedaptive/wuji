// codechi:test zut
use crate::Memory;
use std::io::ErrorKind::*;
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn write_whole_blocked_parent() {
    let m = Memory::new();
    m.write_whole(Path::new("/a"), b"a").unwrap();
    assert_eq!(m.write_whole(Path::new("/a/b"), b"b").unwrap_err().kind(), NotADirectory);
}

#[test]
fn write_whole_clears_the_executable_mark() {
    let m = Memory::new();
    let path = Path::new("/file");
    m.write_whole_executable(path, b"exec").unwrap();
    m.write_whole(path, b"plain").unwrap();
    assert_eq!(m.tree()[path], crate::Node::File(b"plain".to_vec(), 0, 0));
}
