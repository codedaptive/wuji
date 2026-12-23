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
