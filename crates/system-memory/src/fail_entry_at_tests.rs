// codechi:test zut
use crate::Memory;
use std::io::ErrorKind;
use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::FsEntryKind;

#[test]
fn fail_entry_at() {
    let m = Memory::new();
    for folder in ["/a", "/b"] {
        m.create_dir_all(Path::new(folder)).unwrap();
    }
    m.fail_entry_at("/a", ErrorKind::PermissionDenied);
    for (row, path, expected) in [
        ("first entry", "/a", Err(ErrorKind::PermissionDenied)),
        ("repeat entry", "/a", Err(ErrorKind::PermissionDenied)),
        ("sibling", "/b", Ok(Some(FsEntryKind::Folder))),
        ("absent child", "/a/child", Ok(None)),
    ] {
        let result = m.entry(Path::new(path)).map_err(|e| e.kind());
        assert_eq!(result.map(|facts| facts.map(|f| f.kind)), expected, "{row}");
    }
    assert!(matches!(m.list(Path::new("/a")), Ok(Some(_))), "list /a");
    assert_eq!(
        m.read(Path::new("/a")).unwrap_err().kind(),
        ErrorKind::IsADirectory,
        "read /a"
    );
}
