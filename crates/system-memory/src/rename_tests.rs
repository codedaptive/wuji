// codechi:test zut
use crate::Memory;
use std::io::ErrorKind::*;
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn rename_errors() {
    let m = Memory::new();
    m.create_dir_all(Path::new("/dest/sub")).unwrap();
    m.create_dir_all(Path::new("/src")).unwrap();
    for (from, error) in [("/missing", NotFound), ("/src", DirectoryNotEmpty)] {
        assert_eq!(m.rename(Path::new(from), Path::new("/dest")).unwrap_err().kind(), error);
    }
}

#[test]
fn rename_preserves_the_executable_mark() {
    let m = Memory::new();
    m.write_whole_executable(Path::new("/from"), b"file").unwrap();
    m.rename(Path::new("/from"), Path::new("/to")).unwrap();
    assert_eq!(m.tree()[Path::new("/to")], crate::Node::File(b"file".to_vec(), 0, 1));
}
