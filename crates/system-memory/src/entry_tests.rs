// codechi:test zut
use crate::Memory;
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn entry_lengths() {
    let m = Memory::new();
    m.make_link(Path::new("target"), Path::new("/d/link"));
    for (path, len) in [("/d", 0), ("/d/link", 6)] {
        assert_eq!(m.entry(Path::new(path)).unwrap().unwrap().len, len, "{path}");
    }
}
