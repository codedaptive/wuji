use super::TestFiles;
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn write_whole_synced() {
    let files = TestFiles::default();
    files.write_whole_executable(Path::new("root/program"), b"longer").unwrap();
    for (path, bytes, expected) in [
        ("root/new/file", b"first".as_slice(), b"first".as_slice()),
        ("root/program", b"next", b"next"),
        ("root/new/file", b"", b""),
    ] {
        let path = Path::new(path);
        files.write_whole_synced(path, bytes).unwrap();
        assert_eq!(files.read(path).unwrap().unwrap(), expected, "{path:?}");
        assert!(!files.lock().marks.contains(path), "{path:?}");
    }
}
