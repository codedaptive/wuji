use super::TestFiles;
use std::io::ErrorKind;
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn canonicalize() {
    let files = TestFiles::default();
    files.create_dir_all(Path::new("root/real/child")).unwrap();
    files.make_link(Path::new("real/child"), Path::new("root/link"));
    for (path, expected) in [
        ("root/link", Ok(Path::new("root/real/child"))),
        ("root/link/..", Ok(Path::new("root/real"))),
        ("root/link/missing/..", Err(ErrorKind::NotFound)),
        ("root/link/missing", Err(ErrorKind::NotFound)),
        ("", Err(ErrorKind::NotFound)),
    ] {
        assert_eq!(files.canonicalize(Path::new(path)).as_deref().map_err(|e| e.kind()), expected, "{path}");
    }
}
