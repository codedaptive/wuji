// codechi:test zut
use crate::{Memory, Method};
use std::io::{self, ErrorKind};
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn remove_tree_leaves_target() {
    let m = Memory::new();
    m.write_whole(Path::new("/dir/a"), b"a").unwrap();
    m.make_link(Path::new("dir"), Path::new("/link"));
    assert!(m.remove_tree(Path::new("/link")).unwrap());
    assert_eq!(m.read(Path::new("/dir/a")).unwrap().unwrap(), b"a");
}

#[test]
fn remove_tree_refuses_a_listing_refused_folder() {
    let mut failed = Vec::new();
    for (row, target, inject) in [
        ("target marked", "/parent/marked", false),
        ("parent of a marked folder", "/parent", false),
        ("child of a marked folder", "/parent/marked/file", false),
        ("missing child of a marked folder", "/parent/marked/missing", false),
        ("fail_once first", "/parent/marked", true),
    ] {
        if std::panic::catch_unwind(|| {
            let m = Memory::new();
            m.write_whole(Path::new("/parent/marked/file"), b"inside").unwrap();
            m.write_whole(Path::new("/parent/sibling"), b"outside").unwrap();
            m.refuse_listing("/parent/marked");
            let before = m.tree();
            if inject {
                m.fail_once(Method::RemoveTree, io::Error::new(ErrorKind::Interrupted, "injected"));
                let error = m.remove_tree(Path::new(target)).unwrap_err();
                assert_eq!(error.kind(), ErrorKind::Interrupted, "{row}");
                assert_eq!(error.to_string(), "injected", "{row}");
            }
            assert_eq!(m.remove_tree(Path::new(target)).unwrap_err().kind(), ErrorKind::PermissionDenied, "{row}");
            assert_eq!(m.tree(), before, "{row}");
            for (path, bytes) in [
                ("/parent/marked/file", b"inside".as_slice()),
                ("/parent/sibling", b"outside".as_slice()),
            ] {
                assert_eq!(m.read(Path::new(path)).unwrap().as_deref(), Some(bytes), "{row}: {path}");
            }
            assert!(m.list(Path::new("/parent")).unwrap().unwrap().iter().any(|name| name == "marked"), "{row}");
        }).is_err() { failed.push(row); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn remove_tree_drops_marks_under_a_removed_tree() {
    let mut failed = Vec::new();
    for (row, path) in [("marked missing path", "/t/later")] {
        if std::panic::catch_unwind(|| {
            let m = Memory::new();
            m.write_whole(Path::new("/t/f"), b"file").unwrap();
            m.refuse_listing("/t/f");
            m.refuse_listing("/t/later");
            assert_eq!(m.remove_tree(Path::new("/t")).unwrap(), true, "{row}");
            m.create_dir_all(Path::new(path)).unwrap();
            assert_eq!(m.list(Path::new(path)).map_err(|e| e.kind()), Ok(Some(vec![])), "{row}");
        }).is_err() {
            failed.push(row);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
