// codechi:test zut
use crate::Memory;
use std::path::Path;
use wuji_api::FileSystem;
#[test]
fn make_link_preserves_target() {
    let m = Memory::new();
    m.make_link(Path::new("missing"), Path::new("/a/link"));
    assert_eq!(m.tree()[Path::new("/a/link")], crate::Node::Link("missing".into(), 0));
    assert_eq!(m.read(Path::new("/a/link")).unwrap(), None);
}
