// codechi:test zut
use super::TestFiles;
use std::path::Path;
use std::io::ErrorKind;

#[test]
fn resolve() {
    let files = TestFiles::default();
    let mut g = files.lock();
    g.links.insert("root/link".into(), "folder".into());
    g.files.insert("root/folder/file".into(), vec![]);
    g.dirs.insert("root/marked".into());
    g.files.insert("root/marked/file".into(), vec![]);
    g.unreadable.insert("root/marked".into());
    g.links.insert("root/into".into(), "marked/file".into());
    for n in 0..41 {
        g.links.insert(format!("link{n}").into(), format!("link{}", n + 1).into());
    }
    for (path, follow, expected) in [
        ("root/link", false, Ok(Path::new("root/link"))),
        ("root/link", true, Ok(Path::new("root/folder"))),
        ("root/link/file", false, Ok(Path::new("root/folder/file"))),
        ("root/link/file/x", true, Err(ErrorKind::NotADirectory)),
        ("link1", true, Ok(Path::new("link41"))),
        ("link0", true, Err(ErrorKind::Other)),
        ("root/marked/file", false, Err(ErrorKind::PermissionDenied)),
        ("root/marked/file", true, Err(ErrorKind::PermissionDenied)),
        ("root/marked", false, Ok(Path::new("root/marked"))),
        ("root/marked", true, Ok(Path::new("root/marked"))),
        ("root/into", true, Err(ErrorKind::PermissionDenied)),
    ] {
        let result = g.resolve(Path::new(path), follow);
        assert_eq!(result.as_deref().map_err(|e| e.kind()), expected, "{path}, {follow}");
    }
}
