// codechi:test zut
use super::TestFiles;
use std::path::Path;
use std::io::ErrorKind;

#[test]
fn move_entry() {
    let make = || {
        let files = TestFiles::default();
        {
            let mut g = files.lock();
            g.dirs.extend(["root".into(), "root/src".into(), "root/src/sub".into(), "root/empty".into()]);
            g.files.insert("root/src/file".into(), vec![1]);
            g.files.insert("root/src/sub/f".into(), vec![2]);
            g.stamps.insert("root/src/file".into(), 7);
            g.marks.insert("root/src/file".into());
            g.unreadable.insert("root/src/sub".into());
            g.unreadable.insert("root/empty".into());
            g.links.insert("root/src/link".into(), "file".into());
        }
        files
    };
    let mut failures = Vec::new();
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
        ("src/file", "empty/file", ErrorKind::PermissionDenied),
        ("src/sub", "sub", ErrorKind::PermissionDenied),
        ("src/sub/f", "f", ErrorKind::PermissionDenied),
    ] {
        let files = make();
        let root = Path::new("root");
        let result = files.lock().move_entry(&root.join(from), &root.join(to)).map_err(|e| e.kind());
        if result != Err(kind) {
            failures.push(format!("{from} -> {to}: expected {kind:?}, got {result:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
    let files = make();
    let mut g = files.lock();
    let src = Path::new("root/src");
    assert!(g.dirs.contains(src));
    assert!(!g.files.contains_key(src));
    assert!(!g.links.contains_key(src));
    assert_eq!(g.files[&src.join("file")], [1]);
    assert_eq!(g.links[&src.join("link")], Path::new("file"));
    g.move_entry(src, src).unwrap();
    let marked = Path::new("root/empty");
    assert_eq!(g.move_entry(src, marked).map_err(|e| e.kind()), Err(ErrorKind::PermissionDenied));
    assert!(g.dirs.contains(src));
    assert_eq!(g.files[&src.join("file")], [1]);
    assert!(g.unreadable.contains(&src.join("sub")));
    assert!(g.dirs.contains(marked));
    assert!(g.unreadable.contains(marked));
    let dest = Path::new("root/moved");
    g.move_entry(src, dest).unwrap();
    assert!(!g.dirs.contains(src));
    assert!(!g.files.contains_key(&src.join("file")));
    assert!(!g.links.contains_key(&src.join("link")));
    assert!(!g.stamps.contains_key(&src.join("file")));
    assert!(!g.marks.contains(&src.join("file")));
    assert!(g.marks.contains(&dest.join("file")));
    assert!(g.unreadable.contains(&dest.join("sub")));
    assert!(!g.unreadable.contains(&src.join("sub")));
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
