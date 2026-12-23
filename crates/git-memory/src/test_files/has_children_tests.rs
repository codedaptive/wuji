// codechi:test zut
use super::{has_children::has_children, TestFiles};
use std::path::Path;

#[test]
fn child_entries() {
    let files = TestFiles::default();
    let mut g = files.lock();
    g.dirs.insert("dirs/empty".into());
    g.files.insert("files/deep/file".into(), vec![1]);
    g.links.insert("links/link".into(), "target".into());
    for (path, expected) in [
        ("dirs", true), ("dirs/empty", false), ("files", true),
        ("links", true), ("link", false), ("links/link", false),
    ] {
        assert_eq!(has_children(&g, Path::new(path)), expected, "{path}");
    }
}
