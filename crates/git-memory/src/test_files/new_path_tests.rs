use super::TestFiles;
use std::io::ErrorKind;
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn new_path() {
    let files = TestFiles::default();
    files.create_dir_all(Path::new("root/real")).unwrap();
    files.make_link(Path::new("real"), Path::new("root/link"));
    files.create_dir_all(Path::new("root/marked")).unwrap();
    files.set_unreadable(Path::new("root/marked"));
    let g = files.lock();
    let mut failures = Vec::new();
    for (path, expected) in [
        ("root/link/name", Ok(Path::new("root/real/name"))),
        ("root/link", Err(ErrorKind::AlreadyExists)),
        ("root/link/missing/name", Err(ErrorKind::NotFound)),
        ("root/marked/name", Err(ErrorKind::PermissionDenied)),
        ("root/marked/sub/name", Err(ErrorKind::PermissionDenied)),
    ] {
        let actual = g.new_path(Path::new(path));
        let actual = actual.as_deref().map_err(|e| e.kind());
        if actual != expected {
            failures.push(format!("{path}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}
