// codechi:test zut
use super::TestFiles;
use std::path::Path;
use std::io::ErrorKind;

#[test]
fn move_entry() {
    let files = TestFiles::default();
    let mut g = files.lock();
    g.dirs.extend(["root".into(), "root/src".into(), "root/src/sub".into(), "root/empty".into()]);
    g.files.insert("root/src/file".into(), vec![1]);
    g.stamps.insert("root/src/file".into(), 7);
    g.marks.insert("root/src/file".into());
    g.unreadable.insert("root/src/sub".into());
    g.unreadable.insert("root/empty".into());
    g.links.insert("root/src/link".into(), "file".into());
    for (from, to, kind) in [
        ("missing", "empty", ErrorKind::NotFound),
        ("src", "missing/sub", ErrorKind::NotFound),
        ("src", "src/sub", ErrorKind::InvalidInput),
        ("empty", "src", ErrorKind::DirectoryNotEmpty),
        ("src/file", "empty", ErrorKind::IsADirectory),
        ("src/file", "src", ErrorKind::IsADirectory),
        ("src/link", "src", ErrorKind::IsADirectory),
        ("empty", "src/file", ErrorKind::NotADirectory),
        ("empty", "src/link", ErrorKind::NotADirectory),
    ] {
        let root = Path::new("root");
        let result = g.move_entry(&root.join(from), &root.join(to));
        assert_eq!(result.unwrap_err().kind(), kind, "{from} -> {to}");
    }
    let src = Path::new("root/src");
    let dest = Path::new("root/empty");
    assert!(g.dirs.contains(src));
    assert!(!g.files.contains_key(src));
    assert!(!g.links.contains_key(src));
    assert_eq!(g.files[&src.join("file")], [1]);
    assert_eq!(g.links[&src.join("link")], Path::new("file"));
    g.move_entry(src, src).unwrap();
    g.move_entry(src, dest).unwrap();
    assert!(!g.dirs.contains(src));
    assert!(!g.files.contains_key(&src.join("file")));
    assert!(!g.links.contains_key(&src.join("link")));
    assert!(!g.stamps.contains_key(&src.join("file")));
    assert!(!g.marks.contains(&src.join("file")));
    assert!(g.marks.contains(&dest.join("file")));
    assert!(g.unreadable.contains(&dest.join("sub")));
    assert!(!g.unreadable.contains(&src.join("sub")));
    assert!(!g.unreadable.contains(dest));
    assert_eq!(g.files[&dest.join("file")], [1]);
    assert_eq!(g.links[&dest.join("link")], Path::new("file"));
    assert_eq!(g.stamps[&dest.join("file")], 7);
    let target = Path::new("root/target");
    g.move_entry(&dest.join("file"), target).unwrap();
    assert_eq!(g.files[target], [1]);
    assert_eq!(g.stamps[target], 7);
    assert!(g.marks.contains(target));
    assert!(!g.marks.contains(&dest.join("file")));
    g.move_entry(&dest.join("link"), target).unwrap();
    assert_eq!(g.links[target], Path::new("file"));
    assert!(!g.files.contains_key(target));
    assert!(!g.stamps.contains_key(target));
    assert!(!g.marks.contains(target));
}
