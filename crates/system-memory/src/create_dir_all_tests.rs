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
fn create_dir_all_refuses_an_existing_child_under_a_marked_folder() {
    let mut failed = Vec::new();
    for (row, path) in [
        ("existing child", "/marked/child"),
        ("missing beneath unmarked child", "/marked/child/missing"),
    ] {
        if std::panic::catch_unwind(|| {
            let m = Memory::new();
            m.create_dir_all(Path::new("/marked/child")).unwrap();
            m.refuse_listing("/marked");
            let before = m.tree();
            assert_eq!(m.create_dir_all(Path::new(path)).unwrap_err().kind(), PermissionDenied, "{row}");
            assert_eq!(m.tree(), before, "{row}");
        }).is_err() { failed.push(row); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn create_dir_all_blocked() {
    let m = Memory::new();
    m.write_whole(Path::new("/a"), b"").unwrap();
    assert_eq!(m.create_dir_all(Path::new("/a/b")).unwrap_err().kind(), NotADirectory);
}
