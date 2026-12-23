// codechi:test zut
use super::TestFiles;
use std::path::Path;
use std::io::ErrorKind;

#[test]
fn parents() {
    let files = TestFiles::default();
    let mut g = files.lock();
    g.files.insert("file".into(), vec![]);
    g.parents(Path::new("a/b/log")).unwrap();
    assert_eq!(g.parents(Path::new("file/c/log")).unwrap_err().kind(), ErrorKind::NotADirectory);
    for (path, expected) in [("a", true), ("a/b", true), ("a/b/log", false), ("file/c", false)] {
        assert_eq!(g.dirs.contains(Path::new(path)), expected, "{path}");
    }
}
