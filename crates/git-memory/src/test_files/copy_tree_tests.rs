// codechi:test zut
use super::TestFiles;
use std::path::Path;
use wuji_types::BuildDirClone::{Absent, Copied, Kept, Refused};
use wuji_types::DENIED;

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
    let files = TestFiles::default();
    let mut g = files.lock();
    g.dirs.extend(["src".into(), "src/locked".into(), "target".into()]);
    g.files.insert("target/out/file".into(), vec![7]);
    g.links.insert("src/locked/build".into(), "../../target".into());
    g.unreadable.insert("src/locked".into());
    let result = g.copy_tree(Path::new("src"), Path::new("dst"), "locked/build/out");
    assert_eq!(result, Absent { dir: "locked/build/out".into() }, "linked ancestor beneath the mark");
    assert!(!g.files.keys().chain(g.dirs.iter()).any(|path| path.starts_with("dst")), "linked ancestor beneath the mark");
    for (row, marks, dirs, dir, why) in [
        ("marked source", vec!["src/build"], vec!["dst"], "build", format!("clonefile refused: {DENIED}")),
        (
            "marked folder root", vec!["dst"], vec!["dst"], "build",
            format!("could not open dst: {DENIED}; nothing copied"),
        ),
        (
            "marked holder", vec!["dst/a"], vec!["dst", "dst/a"], "a/build",
            format!("clonefile refused: {DENIED}"),
        ),
        (
            "marked ancestor of the holder", vec!["dst/a"], vec!["dst", "dst/a", "dst/a/b"], "a/b/build",
            format!(
                "could not make {}: {DENIED}; nothing copied",
                Path::new("dst").join("a/b/build").parent().unwrap().display()
            ),
        ),
        (
            "existing target in a marked holder", vec!["dst/a"], vec!["dst", "dst/a", "dst/a/build"], "a/build",
            format!("clonefile refused: {DENIED}"),
        ),
        (
            "nested marks: the outermost decides", vec!["dst", "dst/holder"], vec!["dst", "dst/holder"], "holder/x",
            format!("could not open dst: {DENIED}; nothing copied"),
        ),
    ] {
        let files = TestFiles::default();
        let mut g = files.lock();
        g.dirs.extend(dirs.into_iter().map(Into::into));
        g.files.insert(Path::new("src").join(dir).join("file"), vec![7]);
        g.unreadable.extend(marks.into_iter().map(Into::into));
        let before = (g.files.clone(), g.dirs.clone());
        let result = g.copy_tree(Path::new("src"), Path::new("dst"), dir);
        assert_eq!(result, Refused { dir: dir.into(), why }, "{row}");
        assert_eq!((g.files.clone(), g.dirs.clone()), before, "{row}: nothing copied");
    }
}
