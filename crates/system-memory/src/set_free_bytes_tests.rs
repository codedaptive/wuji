// codechi:test zut
use crate::Memory;
use std::path::Path;
use wuji_api::FileSystem;
#[test]
fn set_free_bytes_is_per_volume() {
    let m = Memory::new();
    m.create_dir_all(Path::new("/a/b")).unwrap();
    m.set_volume(Path::new("/a"), 3);
    m.set_free_bytes(3, 42);
    for (path, free) in [("/", u64::MAX), ("/a/b", 42)] {
        assert_eq!(m.free_bytes(Path::new(path)).unwrap(), free, "{path}");
    }
}
