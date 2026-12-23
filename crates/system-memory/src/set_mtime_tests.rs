// codechi:test zut
use crate::{Memory, Node};
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn set_mtime_follows_links_to_the_named_node() {
    let m = Memory::new();
    let file = Path::new("/dir/file");
    m.write_whole(file, b"a").unwrap();
    m.make_link(Path::new("file"), Path::new("/dir/link"));
    m.make_link(Path::new("link"), Path::new("/dir/chain"));
    m.make_link(Path::new("loop"), Path::new("/dir/loop"));
    m.make_link(Path::new("gone"), Path::new("/dir/dangling"));
    for (label, path, secs, read, expected) in [
        ("file", "/dir/file", 11, "/dir/file", Node::File(b"a".to_vec(), 11)),
        ("folder", "/dir", 22, "/dir", Node::Folder(22)),
        ("link sets target", "/dir/link", 33, "/dir/file", Node::File(b"a".to_vec(), 33)),
        ("link own time unchanged", "/dir/link", 34, "/dir/link", Node::Link("file".into(), 0)),
        ("chain sets target", "/dir/chain", 35, "/dir/file", Node::File(b"a".to_vec(), 35)),
    ] {
        m.set_mtime(Path::new(path), secs);
        assert_eq!(m.tree()[Path::new(read)], expected, "{label}");
    }
    let before = m.tree();
    for (label, path) in [("missing", "/missing"), ("dangling", "/dir/dangling"), ("loop", "/dir/loop")] {
        m.set_mtime(Path::new(path), 44);
        assert_eq!(m.tree(), before, "{label} changes nothing");
    }
    m.write_whole(file, b"replacement").unwrap();
    assert_eq!(m.tree()[file], Node::File(b"replacement".to_vec(), 35), "overwrite keeps time");
}
