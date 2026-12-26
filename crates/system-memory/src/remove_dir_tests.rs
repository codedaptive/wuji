// codechi:test zut
use crate::{Memory, Method};
use std::io::ErrorKind::*;
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn remove_dir_refusals_leave_the_tree_intact() {
    let m = Memory::new();
    m.create_dir_all(Path::new("/parent/empty")).unwrap();
    m.make_link(Path::new("/parent/empty"), Path::new("/link"));
    let before = m.tree();
    m.fail_once(Method::RemoveDir, PermissionDenied.into());
    for (path, kind) in [
        ("/parent/empty", PermissionDenied), ("/parent", DirectoryNotEmpty),
        ("/link", NotADirectory), ("/missing", NotFound),
    ] {
        assert_eq!(m.remove_dir(Path::new(path)).unwrap_err().kind(), kind, "{path}");
        assert_eq!(m.tree(), before);
    }
}

#[test]
fn remove_dir_refuses_children_of_marked_folder() {
    let mut failed = Vec::new();
    for path in ["/marked/empty", "/marked/missing"] {
        if std::panic::catch_unwind(|| {
            let m = Memory::new();
            m.create_dir_all(Path::new("/marked/empty")).unwrap();
            m.refuse_listing("/marked");
            let before = m.tree();
            assert_eq!(m.remove_dir(Path::new(path)).unwrap_err().kind(), PermissionDenied, "{path}");
            assert_eq!(m.tree(), before, "{path}");
        }).is_err() { failed.push(path); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn remove_dir_drops_the_listing_mark() {
    let mut failed = Vec::new();
    for (row, nonempty) in [("removed folder", false), ("refused removal", true)] {
        if std::panic::catch_unwind(|| {
            let m = Memory::new();
            let path = Path::new("/p/marked");
            m.create_dir_all(path).unwrap();
            if nonempty {
                m.write_whole(Path::new("/p/marked/file"), b"file").unwrap();
            }
            m.refuse_listing(path);
            if nonempty {
                assert_eq!(m.remove_dir(path).unwrap_err().kind(), DirectoryNotEmpty, "{row}");
                assert_eq!(m.list(path).unwrap_err().kind(), PermissionDenied, "{row}");
            } else {
                assert!(m.remove_dir(path).is_ok(), "{row}");
                m.create_dir_all(path).unwrap();
                assert_eq!(m.list(path).map_err(|e| e.kind()), Ok(Some(vec![])), "{row}");
            }
        }).is_err() {
            failed.push(row);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
