// codechi:test zut
use crate::Memory;
use std::path::Path;
use wuji_api::FileSystem;
#[test]
fn set_volume_nearest_folder_wins() {
    let m = Memory::new();
    m.write_whole(Path::new("/a/b/c/file"), b"").unwrap();
    m.set_volume(Path::new("/a"), 2);
    m.set_volume(Path::new("/a/b"), 9);
    for (path, volume) in [("/", 0), ("/a", 2), ("/a/b/c/file", 9)] {
        assert_eq!(m.volume_of(Path::new(path)).unwrap(), volume, "{path}");
    }
}
