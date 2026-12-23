// codechi:test zut
use crate::Memory;
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn vanish_before_read() {
    let path = Path::new("/a");
    let other = Path::new("/b");
    for nth in [1, 2, 4] {
        let m = Memory::new();
        m.write_whole(path, b"data").unwrap();
        m.write_whole(other, b"other").unwrap();
        m.vanish_before_read(path, nth);
        assert_eq!(m.read(other).unwrap().unwrap(), b"other", "nth={nth}");
        for read in 1..nth {
            assert_eq!(m.read(path).unwrap().unwrap(), b"data", "nth={nth}, read={read}");
        }
        assert_eq!(m.read(path).unwrap(), None, "nth={nth}");
        assert_eq!(m.entry(path).unwrap(), None, "nth={nth}");
        assert_eq!(m.read(path).unwrap(), None, "nth={nth}");
        assert_eq!(m.read(other).unwrap().unwrap(), b"other", "nth={nth}");
        m.write_whole(path, b"back").unwrap();
        assert_eq!(m.read(path).unwrap().unwrap(), b"back", "nth={nth}");
    }
}
