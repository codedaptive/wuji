use super::TestFiles;
use std::io::ErrorKind;
use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::FsEntryKind;

#[test]
fn create_dir() {
    let files = TestFiles::default();
    files.write_whole(Path::new("root/file"), b"keep").unwrap();
    files.make_link(Path::new("missing"), Path::new("root/link"));
    for (path, expected) in [
        ("root/new/child", Err(ErrorKind::NotFound)),
        ("root/new", Ok(())),
        ("root/new", Err(ErrorKind::AlreadyExists)),
        ("root/file", Err(ErrorKind::AlreadyExists)),
        ("root/link", Err(ErrorKind::AlreadyExists)),
    ] {
        assert_eq!(files.create_dir(Path::new(path)).map_err(|e| e.kind()), expected, "{path}");
    }
    assert_eq!(files.entry(Path::new("root/new")).unwrap().unwrap().kind, FsEntryKind::Folder);
}
