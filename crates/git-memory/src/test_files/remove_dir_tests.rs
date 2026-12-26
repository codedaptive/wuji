use super::TestFiles;
use std::io::ErrorKind;
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn remove_dir() {
    let files = TestFiles::default();
    files.create_dir_all(Path::new("root/empty")).unwrap();
    files.write_whole(Path::new("root/full/file"), b"keep").unwrap();
    files.make_link(Path::new("empty"), Path::new("root/link"));
    for (path, expected) in [
        ("root/full", Err(ErrorKind::DirectoryNotEmpty)),
        ("root/full/file", Err(ErrorKind::NotADirectory)),
        ("root/link", Err(ErrorKind::NotADirectory)),
        ("root/empty", Ok(())),
        ("root/empty", Err(ErrorKind::NotFound)),
    ] {
        assert_eq!(files.remove_dir(Path::new(path)).map_err(|e| e.kind()), expected, "{path}");
    }
    assert_eq!(files.read(Path::new("root/full/file")).unwrap().unwrap(), b"keep");
    assert_eq!(files.entry(Path::new("root/empty")).unwrap(), None);
    let locked = Path::new("root/locked");
    files.create_dir_all(locked).unwrap();
    files.set_unreadable(locked);
    assert_eq!(files.measure_tree(locked, &[]).unwrap_err().kind(), ErrorKind::PermissionDenied);
    files.remove_dir(locked).unwrap();
    files.create_dir_all(locked).unwrap();
    assert!(files.measure_tree(locked, &[]).is_ok());
}
