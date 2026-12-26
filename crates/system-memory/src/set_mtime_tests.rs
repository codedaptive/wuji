// codechi:test zut
use crate::{Memory, Node};
use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::DENIED;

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
        ("file", "/dir/file", 11, "/dir/file", Node::File(b"a".to_vec(), 11, 0)),
        ("folder", "/dir", 22, "/dir", Node::Folder(22)),
        ("link sets target", "/dir/link", 33, "/dir/file", Node::File(b"a".to_vec(), 33, 0)),
        ("link own time unchanged", "/dir/link", 34, "/dir/link", Node::Link("file".into(), 0)),
        ("chain sets target", "/dir/chain", 35, "/dir/file", Node::File(b"a".to_vec(), 35, 0)),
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
    assert_eq!(m.tree()[file], Node::File(b"replacement".to_vec(), 35, 0), "overwrite keeps time");
}

#[test]
fn set_mtime_panics_beneath_a_marked_folder() {
    let m = Memory::new();
    m.write_whole(Path::new("/m/f"), b"file").unwrap();
    m.refuse_listing("/m");
    let panic = std::panic::catch_unwind(|| m.set_mtime(Path::new("/m/f"), 5)).unwrap_err();
    assert_eq!(*panic.downcast::<String>().unwrap(), format!("set_mtime /m/f: {DENIED}"));
}

#[test]
fn set_mtime_preserves_the_executable_mark() {
    let m = Memory::new();
    let path = Path::new("/file");
    m.write_whole_executable(path, b"file").unwrap();
    m.set_mtime(path, 42);
    assert_eq!(m.tree()[path], Node::File(b"file".to_vec(), 42, 1));
}
