// codechi:test zut
use super::TestFiles;
use std::path::{Path, PathBuf};
use wuji_api::FileSystem;

#[test]
fn make_link() {
    let files = TestFiles::default();
    files.create_dir_all(Path::new("/d")).unwrap();
    files.write_whole(Path::new("/d/target"), b"x").unwrap();
    files.make_link(Path::new("/d/target"), Path::new("/d/link"));
    let g = files.lock();
    assert_eq!(g.stamps.get(Path::new("/d/target")), Some(&1));
    assert_eq!(g.stamps.get(Path::new("/d/link")), Some(&2));
    assert_eq!(g.links.get(Path::new("/d/link")), Some(&PathBuf::from("/d/target")));
}
