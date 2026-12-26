// codechi:test zut
use crate::Memory;
use std::io::ErrorKind::*;
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn create_dir_all_refuses_new_path_under_marked_folder() {
    let m = Memory::new();
    m.create_dir_all(Path::new("/marked")).unwrap();
    m.refuse_listing("/marked");
    let before = m.tree();
    assert_eq!(m.create_dir_all(Path::new("/marked/new/child")).unwrap_err().kind(), PermissionDenied);
    assert_eq!(m.tree(), before);
    assert!(m.create_dir_all(Path::new("/marked")).is_ok());
    assert_eq!(m.tree(), before);
}

#[test]
fn create_dir_all_blocked() {
    let m = Memory::new();
    m.write_whole(Path::new("/a"), b"").unwrap();
    assert_eq!(m.create_dir_all(Path::new("/a/b")).unwrap_err().kind(), NotADirectory);
}
