// codechi:test zut
use crate::Memory;
use std::io::ErrorKind::*;
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn list_link_and_file() {
    let m = Memory::new();
    m.write_whole(Path::new("/dir/sub/file"), b"").unwrap();
    m.make_link(Path::new("dir"), Path::new("/link"));
    assert_eq!(m.list(Path::new("/link")).unwrap().unwrap(), ["sub"]);
    assert_eq!(m.list(Path::new("/dir/sub/file")).unwrap_err().kind(), NotADirectory);
}
