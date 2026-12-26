// codechi:test zut
use super::TestFiles;
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn set_unreadable() {
    let rows: [(&str, fn()); 7] = [
        ("folder is marked", || {
            let files = TestFiles::default();
            files.create_dir_all(Path::new("/d/sub")).unwrap();
            files.set_unreadable(Path::new("/d/sub"));
            assert!(files.lock().unreadable.contains(Path::new("/d/sub")));
        }),
        ("link marks target folder", || {
            let files = TestFiles::default();
            files.create_dir_all(Path::new("/d/sub")).unwrap();
            files.make_link(Path::new("/d/sub"), Path::new("/d/link"));
            files.set_unreadable(Path::new("/d/link"));
            let g = files.lock();
            assert!(g.unreadable.contains(Path::new("/d/sub")));
            assert!(!g.unreadable.contains(Path::new("/d/link")));
        }),
        ("file is not marked", || {
            let files = TestFiles::default();
            files.write_whole(Path::new("/d/file"), b"x").unwrap();
            files.set_unreadable(Path::new("/d/file"));
            assert!(files.lock().unreadable.is_empty());
        }),
        ("missing path is not marked", || {
            let files = TestFiles::default();
            files.set_unreadable(Path::new("/d/missing"));
            assert!(files.lock().unreadable.is_empty());
        }),
        ("beneath a marked folder panics", || {
            let files = TestFiles::default();
            let inner = Path::new("/d/sub/inner");
            files.create_dir_all(inner).unwrap();
            files.set_unreadable(Path::new("/d/sub"));
            assert!(std::panic::catch_unwind(|| files.set_unreadable(inner)).is_err());
            assert!(!files.lock().unreadable.contains(inner));
        }),
        ("through a file panics", || {
            let files = TestFiles::default();
            files.write_whole(Path::new("/d/f"), b"x").unwrap();
            assert!(std::panic::catch_unwind(|| files.set_unreadable(Path::new("/d/f/x"))).is_err());
            assert!(files.lock().unreadable.is_empty());
        }),
        ("through a link loop panics", || {
            let files = TestFiles::default();
            files.make_link(Path::new("/d/loop"), Path::new("/d/loop"));
            assert!(std::panic::catch_unwind(|| files.set_unreadable(Path::new("/d/loop"))).is_err());
            assert!(files.lock().unreadable.is_empty());
        }),
    ];
    let mut failures = Vec::new();
    for (name, row) in rows {
        if std::panic::catch_unwind(row).is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
