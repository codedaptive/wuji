// codechi:test zut
use super::{is_folder::is_folder, TestFiles};
use std::path::Path;

#[test]
fn explicit_and_implicit_folders() {
    let files = TestFiles::default();
    let mut g = files.lock();
    g.dirs.insert("empty".into());
    g.files.insert("parent/file".into(), vec![1]);
    g.links.insert("link".into(), "empty".into());
    for (path, expected) in [
        ("empty", true), ("parent", true), ("parent/file", false),
        ("link", false), ("missing", false),
    ] {
        assert_eq!(is_folder(&g, Path::new(path)), expected, "{path}");
    }
}
