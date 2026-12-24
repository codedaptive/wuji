// codechi:test zut
use crate::Memory;
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn resolve_bounds_link_chains() {
    let m = Memory::new();
    m.make_link(Path::new("b"), Path::new("/a"));
    m.make_link(Path::new("a"), Path::new("/b"));
    assert!(m.read(Path::new("/a")).is_err());
}
