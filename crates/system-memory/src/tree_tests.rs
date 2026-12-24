// codechi:test zut
use crate::Memory;
use std::path::Path;
use wuji_api::FileSystem;
use crate::Node;

#[test]
fn tree_is_a_snapshot() {
    let m = Memory::new();
    m.write_whole(Path::new("/a/file"), b"a").unwrap();
    let tree = m.tree();
    m.remove_tree(Path::new("/a")).unwrap();
    assert_eq!(tree.get(Path::new("/a")), Some(&Node::Folder(0)));
    assert_eq!(tree.get(Path::new("/a/file")), Some(&Node::File(vec![97], 0, 0)));
    assert!(!m.tree().contains_key(Path::new("/a/file")));
}
