// codechi:test zut
use crate::{Memory, Node};
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn set_link_mtime_sets_the_named_node_itself() {
    let m = Memory::new();
    m.write_whole(Path::new("/dir/file"), b"a").unwrap();
    m.make_link(Path::new("dir"), Path::new("/up"));
    m.make_link(Path::new("file"), Path::new("/dir/link"));
    for (label, path, secs, read, expected) in [
        ("link itself", "/dir/link", 33, "/dir/link", Node::Link("file".into(), 33)),
        ("target unchanged", "/dir/link", 33, "/dir/file", Node::File(b"a".to_vec(), 0, 0)),
        ("parent link followed", "/up/link", 44, "/dir/link", Node::Link("file".into(), 44)),
        ("file", "/dir/file", 55, "/dir/file", Node::File(b"a".to_vec(), 55, 0)),
    ] {
        m.set_link_mtime(Path::new(path), secs);
        assert_eq!(m.tree()[Path::new(read)], expected, "{label}");
    }
    let before = m.tree();
    m.set_link_mtime(Path::new("/missing"), 66);
    assert_eq!(m.tree(), before, "missing path changes nothing");
}

#[test]
fn set_link_mtime_preserves_the_executable_mark() {
    let m = Memory::new();
    let path = Path::new("/file");
    m.write_whole_executable(path, b"file").unwrap();
    m.set_link_mtime(path, 42);
    assert_eq!(m.tree()[path], Node::File(b"file".to_vec(), 42, 1));
}
