// codechi:test zut
use super::TestFiles;
use std::path::Path;

#[test]
fn beneath_unreadable() {
    let files = TestFiles::default();
    let mut g = files.lock();
    g.unreadable.insert("root/m".into());
    let mut failures = Vec::new();
    for (name, path, expected) in [
        ("direct child", "root/m/x", true),
        ("deeper path", "root/m/sub/x", true),
        ("marked folder itself", "root/m", false),
        ("unrelated sibling", "root/other", false),
        ("name starts with the marked name", "root/m2/x", false),
    ] {
        if g.beneath_unreadable(Path::new(path)) != expected {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
