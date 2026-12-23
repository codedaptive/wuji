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
    for (path, expected) in [
        ("/files/root/link", Ok(Path::new("/files/root/file"))),
        ("/files/root/../root", Ok(Path::new("/files/root"))),
        ("/files/root/file/more", Err(ErrorKind::NotFound)),
        ("/files/root/missing", Err(ErrorKind::NotFound)),
    ] {
        assert_eq!(g.canonical(Path::new(path)).as_deref().map_err(|e| e.kind()), expected, "{path}");
    }
}
