// codechi:test zut
use super::TestFiles;
use std::path::Path;
use wuji_types::BuildDirClone::{Absent, Copied, Kept, Refused};

#[test]
fn copy_tree() {
    let files = TestFiles::default();
    let mut g = files.lock();
    g.dirs.insert("src/build".into());
    g.files.insert("src/build/file".into(), vec![7]);
    g.files.insert("blocked".into(), vec![9]);
    g.dirs.insert("src/locked".into());
    g.files.insert("src/locked/file".into(), vec![1]);
    g.unreadable.insert("src/locked".into());
    for (dir, expected) in [
        ("build", Copied { dir: "build".into() }),
        ("build", Kept { dir: "build".into() }),
        ("missing", Absent { dir: "missing".into() }),
    ] {
        assert_eq!(g.copy_tree(Path::new("src"), Path::new("dst"), dir), expected);
    }
    assert_eq!(g.files[Path::new("dst/build/file")], [7]);
    let result = g.copy_tree(Path::new("src"), Path::new("blocked"), "build");
    assert!(matches!(result, Refused { dir, .. } if dir == "build"));
    assert!(!g.dirs.contains(Path::new("blocked/build")));
    assert!(!g.files.contains_key(Path::new("blocked/build/file")));
    let result = g.copy_tree(Path::new("src"), Path::new("dst"), "locked");
    assert!(matches!(result, Refused { dir, .. } if dir == "locked"));
    assert!(!g.files.contains_key(Path::new("dst/locked/file")));
    assert!(!g.dirs.contains(Path::new("dst/locked")));
    let files = TestFiles::default();
    let mut g = files.lock();
    g.dirs.extend(["src".into(), "src/build".into()]);
    g.files.insert("src/build/file".into(), vec![7]);
    g.unreadable.insert("src".into());
    let result = g.copy_tree(Path::new("src"), Path::new("dst"), "build");
    assert_eq!(result, Absent { dir: "build".into() }, "source beneath the mark");
    assert!(!g.files.contains_key(Path::new("dst/build/file")), "source beneath the mark");
    assert!(!g.dirs.contains(Path::new("dst/build")), "source beneath the mark");
}
