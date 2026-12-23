// codechi:test zut
use super::TestFiles;
use std::path::Path;

#[test]
fn stamp() {
    let files = TestFiles::default();
    let mut g = files.lock();
    for (path, expected) in [("first", 1), ("next", 2), ("first", 3)] {
        g.stamp(Path::new(path));
        assert_eq!(g.stamps[Path::new(path)], expected);
    }
}
