use super::TestFiles;
use std::io::ErrorKind;
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn write_new() {
    let files = TestFiles::default();
    files.create_dir_all(Path::new("root")).unwrap();
    files.make_link(Path::new("missing"), Path::new("root/link"));
    for (path, mode, bytes, expected) in [
        ("root/file", Some(0o755), b"first".as_slice(), Ok(())),
        ("root/file", None, b"next", Err(ErrorKind::AlreadyExists)),
        ("root/link", None, b"next", Err(ErrorKind::AlreadyExists)),
        ("root", None, b"next", Err(ErrorKind::AlreadyExists)),
        ("absent/file", None, b"next", Err(ErrorKind::NotFound)),
    ] {
        assert_eq!(files.write_new(Path::new(path), bytes, mode).map_err(|e| e.kind()), expected, "{path}");
    }
    assert_eq!(files.read(Path::new("root/file")).unwrap().unwrap(), b"first");
    assert!(!files.lock().marks.contains(Path::new("root/file")));
}
