// codechi:test zut
use crate::Memory;
use std::path::Path;
use wuji_api::FileSystem;
#[test]
fn vanish_before_remove_is_path_specific_and_once() {
    let m = Memory::new();
    m.vanish_before_remove(Path::new("/a"));
    for (path, removed) in [("/b", true), ("/a", false), ("/a", true)] {
        let path = Path::new(path);
        m.write_whole(path, b"data").unwrap();
        assert_eq!(m.remove_file(path).unwrap(), removed, "{path:?}");
        assert_eq!(m.entry(path).unwrap(), None);
    }
}
