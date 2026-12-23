// codechi:test zut
use crate::{Memory, Node};
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn set_mtime_changes_only_the_named_node() {
    let m = Memory::new();
    let file = Path::new("/dir/file");
    m.write_whole(file, b"a").unwrap();
    m.make_link(Path::new("file"), Path::new("/dir/link"));
    for (label, path, secs, expected) in [
        ("file", "/dir/file", 11, Node::File(b"a".to_vec(), 11)),
        ("folder", "/dir", 22, Node::Folder(22)),
        ("link", "/dir/link", 33, Node::Link("file".into(), 33)),
    ] {
        m.set_mtime(Path::new(path), secs);
        assert_eq!(m.tree()[Path::new(path)], expected, "{label}");
    }
    let before = m.tree();
    assert_eq!(before[file], Node::File(b"a".to_vec(), 11), "link leaves target alone");
    m.set_mtime(Path::new("/missing"), 44);
    assert_eq!(m.tree(), before, "missing path changes nothing");
    m.write_whole(file, b"replacement").unwrap();
    assert_eq!(m.tree()[file], Node::File(b"replacement".to_vec(), 11), "overwrite keeps time");
}
