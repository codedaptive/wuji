// codechi:test zut
use super::TestFiles;
use std::ffi::OsString;
use std::io::ErrorKind;
use std::path::Path;

#[test]
fn list() {
    let files = TestFiles::default();
    let mut g = files.lock();
    g.dirs.extend(["root".into(), "root/plain".into(), "root/marked".into(), "root/marked/sub".into()]);
    g.files.insert("root/plain/b".into(), vec![]);
    g.files.insert("root/plain/a/deep".into(), vec![]);
    g.links.insert("root/plain/c".into(), "b".into());
    g.files.insert("root/marked/sub/f".into(), vec![]);
    g.unreadable.insert("root/marked".into());
    for (name, dir, expected) in [
        ("the marked folder", "root/marked", Err(ErrorKind::PermissionDenied)),
        ("a folder beneath the mark", "root/marked/sub", Err(ErrorKind::PermissionDenied)),
        ("an ordinary folder", "root/plain", Ok(Some(["a", "b", "c"].map(OsString::from).to_vec()))),
        ("a missing folder", "root/missing", Ok(None)),
        ("a file", "root/plain/b", Err(ErrorKind::NotADirectory)),
    ] {
        assert_eq!(g.list(Path::new(dir)).map_err(|e| e.kind()), expected, "{name}");
    }
}
