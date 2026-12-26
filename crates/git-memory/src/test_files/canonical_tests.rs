// codechi:test zut
use super::TestFiles;
use std::path::Path;
use std::io::ErrorKind;

#[test]
fn canonical() {
    let files = TestFiles::default();
    use wuji_api::FileSystem;
    files.create_dir_all(Path::new("/files/root")).unwrap();
    let mut g = files.lock();
    g.files.insert("/files/root/file".into(), vec![]);
    g.links.insert("/files/root/link".into(), "file".into());
    g.dirs.insert("/files/root/m".into());
    g.files.insert("/files/root/m/x".into(), vec![]);
    g.links.insert("/files/root/m/l".into(), "x".into());
    g.links.insert("/files/root/into".into(), "m/x".into());
    g.unreadable.insert("/files/root/m".into());
    for (path, expected) in [
        ("/files/root/m", Ok(Path::new("/files/root/m"))),
        ("/files/root/m/x", Err(ErrorKind::PermissionDenied)),
        ("/files/root/m/l", Err(ErrorKind::PermissionDenied)),
        ("/files/root/into", Err(ErrorKind::PermissionDenied)),
        ("/files/root/m/x/tail", Err(ErrorKind::PermissionDenied)),
        ("/files/root/link", Ok(Path::new("/files/root/file"))),
        ("/files/root/../root", Ok(Path::new("/files/root"))),
        ("/files/root/file/more", Err(ErrorKind::NotFound)),
        ("/files/root/missing", Err(ErrorKind::NotFound)),
    ] {
        assert_eq!(g.canonical(Path::new(path)).as_deref().map_err(|e| e.kind()), expected, "{path}");
    }
    for path in [Path::new("/files/root/into"), Path::new("/files/root/m/x/tail")] {
        assert_eq!(wuji_types::realpath_forgiving(path, |p| g.canonical(p)), path, "{path:?}");
    }
}
