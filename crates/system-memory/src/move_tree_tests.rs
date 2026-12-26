// codechi:test zut
use crate::Memory;
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn rename_onto_folder_preserves_both_entries_on_refusal() {
    use std::io::ErrorKind::{DirectoryNotEmpty, IsADirectory};

    let m = Memory::new();
    m.write_whole(Path::new("/file"), b"source").unwrap();
    m.make_link(Path::new("/file"), Path::new("/link"));
    m.create_dir_all(Path::new("/folder")).unwrap();
    m.create_dir_all(Path::new("/empty")).unwrap();
    m.write_whole(Path::new("/full/child"), b"destination").unwrap();
    let before = m.tree();
    let mut mismatches = Vec::new();
    for (from, to, expected) in [
        ("/file", "/full", IsADirectory),
        ("/link", "/full", IsADirectory),
        ("/file", "/empty", IsADirectory),
        ("/folder", "/full", DirectoryNotEmpty),
    ] {
        let actual = m.rename(Path::new(from), Path::new(to)).unwrap_err().kind();
        assert_eq!(m.tree(), before, "{from} -> {to}");
        if actual != expected {
            mismatches.push((from, to, actual, expected));
        }
    }
    assert!(mismatches.is_empty(), "{mismatches:?}");
}

#[test]
fn rename_moves_subtree_including_links() {
    let m = Memory::new();
    m.write_whole(Path::new("/old/sub/a"), b"one").unwrap();
    m.make_link(Path::new("sub/a"), Path::new("/old/link"));
    m.rename(Path::new("/old"), Path::new("/new")).unwrap();
    assert_eq!(m.entry(Path::new("/old/sub/a")).unwrap(), None);
    assert_eq!(m.read(Path::new("/new/link")).unwrap().unwrap(), b"one");
    m.rename(Path::new("/new/link"), Path::new("/other")).unwrap();
    assert_eq!(m.tree()[Path::new("/other")], crate::Node::Link("sub/a".into(), 0));
}

#[test]
fn rename_carries_the_listing_mark() {
    use std::io::ErrorKind::{DirectoryNotEmpty, PermissionDenied};

    let mut failed = Vec::new();
    for row in ["moves the mark", "parent move carries a marked child", "replaced empty folder drops its mark", "refused rename keeps the mark"] {
        if std::panic::catch_unwind(|| {
            let m = Memory::new();
            match row {
                "moves the mark" => {
                    m.create_dir_all(Path::new("/a")).unwrap();
                    m.refuse_listing("/a");
                    assert!(m.rename(Path::new("/a"), Path::new("/b")).is_ok(), "{row}");
                    assert_eq!(m.list(Path::new("/b")).map_err(|e| e.kind()), Err(PermissionDenied), "{row}");
                    m.create_dir_all(Path::new("/a")).unwrap();
                    assert_eq!(m.list(Path::new("/a")).map_err(|e| e.kind()), Ok(Some(vec![])), "{row}");
                }
                "parent move carries a marked child" => {
                    m.write_whole(Path::new("/p/child/f"), b"file").unwrap();
                    m.refuse_listing("/p/child");
                    assert!(m.rename(Path::new("/p"), Path::new("/q")).is_ok(), "{row}");
                    assert_eq!(m.list(Path::new("/q/child")).map_err(|e| e.kind()), Err(PermissionDenied), "{row}");
                    assert_eq!(m.list(Path::new("/q")).unwrap(), Some(vec!["child".into()]), "{row}");
                    m.create_dir_all(Path::new("/p/child")).unwrap();
                    assert_eq!(m.list(Path::new("/p/child")).map_err(|e| e.kind()), Ok(Some(vec![])), "{row}");
                }
                "replaced empty folder drops its mark" => {
                    m.create_dir_all(Path::new("/src")).unwrap();
                    m.create_dir_all(Path::new("/dst")).unwrap();
                    m.refuse_listing("/dst");
                    assert!(m.rename(Path::new("/src"), Path::new("/dst")).is_ok(), "{row}");
                    assert_eq!(m.list(Path::new("/dst")).map_err(|e| e.kind()), Ok(Some(vec![])), "{row}");
                }
                "refused rename keeps the mark" => {
                    m.create_dir_all(Path::new("/src")).unwrap();
                    m.write_whole(Path::new("/full/file"), b"file").unwrap();
                    m.refuse_listing("/src");
                    assert_eq!(m.rename(Path::new("/src"), Path::new("/full")).unwrap_err().kind(), DirectoryNotEmpty, "{row}");
                    assert_eq!(m.list(Path::new("/src")).unwrap_err().kind(), PermissionDenied, "{row}");
                    assert_eq!(m.list(Path::new("/full")).unwrap(), Some(vec!["file".into()]), "{row}");
                }
                _ => unreachable!(),
            }
        }).is_err() {
            failed.push(row);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
