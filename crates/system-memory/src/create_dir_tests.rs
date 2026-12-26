// codechi:test zut
use crate::{Memory, Method};
use std::io::ErrorKind::*;
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn create_dir_refuses_child_of_marked_folder() {
    let mut failed = Vec::new();
    for path in ["/marked/new", "/marked/existing"] {
        if std::panic::catch_unwind(|| {
            let m = Memory::new();
            m.create_dir_all(Path::new("/marked/existing")).unwrap();
            m.refuse_listing("/marked");
            let before = m.tree();
            assert_eq!(m.create_dir(Path::new(path)).unwrap_err().kind(), PermissionDenied, "{path}");
            assert_eq!(m.tree(), before, "{path}");
        }).is_err() { failed.push(path); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn create_dir_keeps_existing_nodes_and_checks_once() {
    let m = Memory::new();
    m.write_whole(Path::new("/file"), b"keep").unwrap();
    m.make_link(Path::new("missing"), Path::new("/link"));
    let before = m.tree();
    m.fail_once(Method::CreateDir, PermissionDenied.into());
    for (path, kind) in [("/new", PermissionDenied), ("/file", AlreadyExists), ("/link", AlreadyExists)] {
        assert_eq!(m.create_dir(Path::new(path)).unwrap_err().kind(), kind, "{path}");
        assert_eq!(m.tree(), before);
    }
}
