// codechi:test zut
use crate::Memory;
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn entry_refuses_a_path_beneath_a_marked_folder() {
    let m = Memory::new();
    m.write_whole(Path::new("/m/f"), b"file").unwrap();
    m.make_link(Path::new("/m"), Path::new("/l"));
    m.refuse_listing("/m");
    let mut failed = Vec::new();
    for (path, expected) in [
        ("/m/f", Err(std::io::ErrorKind::PermissionDenied)),
        ("/m/missing", Err(std::io::ErrorKind::PermissionDenied)),
        ("/l/f", Err(std::io::ErrorKind::PermissionDenied)),
        ("/m", Ok(Some(wuji_types::FsEntryKind::Folder))),
    ] {
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let actual = m.entry(Path::new(path)).map(|entry| entry.map(|entry| entry.kind)).map_err(|error| error.kind());
            assert_eq!(actual, expected, "{path}");
        })).is_err() { failed.push(path); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn entry_lengths() {
    let m = Memory::new();
    m.make_link(Path::new("target"), Path::new("/d/link"));
    for (path, len) in [("/d", 0), ("/d/link", 6)] {
        assert_eq!(m.entry(Path::new(path)).unwrap().unwrap().len, len, "{path}");
    }
}
