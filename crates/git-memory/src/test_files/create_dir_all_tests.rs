// codechi:test zut
use super::TestFiles;
use std::io::ErrorKind;
use std::path::Path;

type Row = (&'static str, &'static str, Result<(), ErrorKind>, &'static [(&'static str, bool)]);

#[test]
fn create_dir_all() {
    let files = TestFiles::default();
    let mut g = files.lock();
    g.dirs.extend(["root".into(), "root/marked".into(), "root/marked/old".into()]);
    g.unreadable.insert("root/marked".into());
    let rows: [Row; 4] = [
        ("the marked folder", "root/marked", Ok(()), &[("root/marked", true)]),
        ("a new child under the mark", "root/marked/new", Err(ErrorKind::PermissionDenied), &[("root/marked/new", false)]),
        ("an existing child under the mark", "root/marked/old", Err(ErrorKind::PermissionDenied), &[("root/marked/old", true)]),
        ("an ordinary nested path", "top/a/b", Ok(()), &[("top", true), ("top/a", true), ("top/a/b", true)]),
    ];
    for (name, path, expected, present) in rows {
        assert_eq!(g.create_dir_all(Path::new(path)).map_err(|e| e.kind()), expected, "{name}");
        for (dir, held) in present {
            assert_eq!(g.dirs.contains(Path::new(dir)), *held, "{name}: {dir}");
        }
    }
}
