// codechi:test zut
use crate::{Memory, Method};
use std::io::ErrorKind::PermissionDenied;
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn fail_once_after_skips_then_fails_once() {
    for (label, skip, read_first, expected) in [
        ("skip 0", 0, false, [Some(PermissionDenied), None, None]),
        ("skip 1", 1, false, [None, Some(PermissionDenied), None]),
        ("other method first", 1, true, [None, Some(PermissionDenied), None]),
    ] {
        let m = Memory::new();
        let paths = [("/a", "/to-a"), ("/b", "/to-b"), ("/c", "/to-c")];
        for (from, _) in paths {
            m.write_whole(Path::new(from), b"file").unwrap();
        }
        m.fail_once_after(Method::Rename, skip, PermissionDenied.into());
        if read_first {
            assert_eq!(m.read(Path::new("/a")).unwrap(), Some(b"file".to_vec()), "{label}");
        }
        let outcomes = paths.map(|(from, to)| m.rename(Path::new(from), Path::new(to)).err().map(|e| e.kind()));
        assert_eq!(outcomes, expected, "{label}");
    }
}
