// codechi:test zut
use crate::Memory;
use std::path::Path;
use wuji_api::FileSystem;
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
