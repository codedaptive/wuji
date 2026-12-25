// codechi:test zut
use crate::{Memory, Method};
use std::io::ErrorKind::*;
use std::path::Path;
use wuji_api::FileSystem;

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
