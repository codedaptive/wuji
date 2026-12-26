// codechi:test zut
use crate::{Memory, Method, Node};
use std::io::ErrorKind::*;
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn write_new_refuses_child_of_marked_folder() {
    let mut failed = Vec::new();
    for path in ["/marked/new", "/marked/existing"] {
        if std::panic::catch_unwind(|| {
            let m = Memory::new();
            m.write_whole(Path::new("/marked/existing"), b"kept").unwrap();
            m.refuse_listing("/marked");
            let before = m.tree();
            assert_eq!(m.write_new(Path::new(path), b"file", None).unwrap_err().kind(), PermissionDenied, "{path}");
            assert_eq!(m.tree(), before, "{path}");
        }).is_err() { failed.push(path); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn write_new_keeps_mode_and_requires_a_vacant_path() {
    let m = Memory::new();
    m.make_link(Path::new("missing"), Path::new("/link"));
    m.fail_once(Method::WriteNew, PermissionDenied.into());
    for (path, kind) in [("/new", PermissionDenied), ("/link", AlreadyExists), ("/absent/f", NotFound)] {
        assert_eq!(m.write_new(Path::new(path), b"", None).unwrap_err().kind(), kind, "{path}");
    }
    for (name, mode, bits, runnable) in [
        ("/new", None, 0, !cfg!(unix)), ("/plain", Some(0o644), 0o644, !cfg!(unix)),
        ("/owner", Some(0o700), 0o700, true), ("/group", Some(0o010), 0o010, true),
        ("/other", Some(0o001), 0o001, true),
    ] {
        let path = Path::new(name);
        m.write_new(path, b"x", mode).unwrap();
        assert_eq!(m.tree()[path], Node::File(vec![b'x'], 0, bits), "{name}");
        assert_eq!(m.runnable(path), runnable, "{name}");
    }
}
