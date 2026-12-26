// codechi:test zut
use crate::Memory;
use std::io::ErrorKind::*;
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn remove_file_refuses_child_of_marked_folder() {
    let m = Memory::new();
    m.write_whole(Path::new("/marked/file"), b"kept").unwrap();
    m.refuse_listing("/marked");
    let before = m.tree();
    assert_eq!(m.remove_file(Path::new("/marked/file")).unwrap_err().kind(), PermissionDenied);
    assert_eq!(m.tree(), before);
    assert_eq!(m.read(Path::new("/marked/file")).unwrap().as_deref(), Some(b"kept".as_slice()));
}

#[test]
fn remove_file_link_not_folder() {
    let m = Memory::new();
    m.create_dir_all(Path::new("/dir")).unwrap();
    m.make_link(Path::new("dir"), Path::new("/link"));
    assert!(m.remove_file(Path::new("/link")).unwrap());
    #[cfg(target_os = "macos")]
    let want = (PermissionDenied, 1);
    #[cfg(target_os = "linux")]
    let want = (IsADirectory, 21);
    #[cfg(windows)]
    let want = (PermissionDenied, 5);
    let err = m.remove_file(Path::new("/dir")).unwrap_err();
    assert_eq!((err.kind(), err.raw_os_error()), (want.0, Some(want.1)));
}
