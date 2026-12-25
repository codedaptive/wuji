use super::TestFiles;
use std::io::ErrorKind;
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn new_path() {
    let files = TestFiles::default();
    files.create_dir_all(Path::new("root/real")).unwrap();
    files.make_link(Path::new("real"), Path::new("root/link"));
    let g = files.lock();
    for (path, expected) in [
        ("root/link/name", Ok(Path::new("root/real/name"))),
        ("root/link", Err(ErrorKind::AlreadyExists)),
        ("root/link/missing/name", Err(ErrorKind::NotFound)),
    ] {
        assert_eq!(g.new_path(Path::new(path)).as_deref().map_err(|e| e.kind()), expected, "{path}");
    }
}
