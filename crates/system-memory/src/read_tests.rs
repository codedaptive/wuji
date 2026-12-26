// codechi:test zut
use crate::Memory;
use std::io::ErrorKind::*;
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn read_refuses_a_path_beneath_a_marked_folder() {
    let m = Memory::new();
    m.write_whole(Path::new("/m/f"), b"file").unwrap();
    m.refuse_listing("/m");
    let mut failed = Vec::new();
    for path in ["/m/f", "/m/missing"] {
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            assert_eq!(m.read(Path::new(path)).map_err(|error| error.kind()), Err(PermissionDenied), "{path}");
        })).is_err() { failed.push(path); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn read_follows_chain() {
    let m = Memory::new();
    m.write_whole(Path::new("/dir/file"), b"ok").unwrap();
    m.make_link(Path::new("dir/file"), Path::new("/first"));
    m.make_link(Path::new("first"), Path::new("/second"));
    assert_eq!(m.read(Path::new("/second")).unwrap().unwrap(), b"ok");
    m.make_link(Path::new("dir"), Path::new("/link"));
    assert_eq!(m.read(Path::new("/link")).unwrap_err().kind(), IsADirectory);
}

#[test]
fn vanish_before_read_drops_the_mark_of_a_vanished_folder() {
    let m = Memory::new();
    let path = Path::new("/a");
    m.create_dir_all(path).unwrap();
    m.refuse_listing(path);
    m.vanish_before_read(path, 1);
    assert_eq!(m.read(path).unwrap(), None, "vanished folder");
    m.create_dir_all(path).unwrap();
    assert_eq!(m.list(path).map_err(|e| e.kind()), Ok(Some(vec![])), "vanished folder");
}
