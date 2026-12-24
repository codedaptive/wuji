// codechi:test zut
use crate::Memory;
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
