// codechi:test zut
use super::TestFiles;
use std::path::Path;
use wuji_api::FileSystem;

fn stamp_of(files: &TestFiles, path: &str) -> Option<u64> {
    files.lock().stamps.get(Path::new(path)).copied()
}

fn folder() -> TestFiles {
    let files = TestFiles::default();
    files.create_dir_all(Path::new("/d")).unwrap();
    files
}

#[test]
fn set_mtime() {
    let rows: [(&str, fn()); 7] = [
        ("set on a written file raises the clock", || {
            let files = folder();
            files.write_whole(Path::new("/d/f"), b"x").unwrap();
            files.set_mtime(Path::new("/d/f"), 50);
            assert_eq!(stamp_of(&files, "/d/f"), Some(50), "set on a written file raises the clock");
            files.write_whole(Path::new("/d/g"), b"y").unwrap();
            assert_eq!(stamp_of(&files, "/d/g"), Some(51), "set on a written file raises the clock");
        }),
        ("a lower time never lowers the clock", || {
            let files = folder();
            files.write_whole(Path::new("/d/a"), b"x").unwrap();
            files.write_whole(Path::new("/d/b"), b"y").unwrap();
            files.set_mtime(Path::new("/d/a"), 1);
            assert_eq!(stamp_of(&files, "/d/a"), Some(1), "a lower time never lowers the clock");
            files.write_whole(Path::new("/d/c"), b"z").unwrap();
            assert_eq!(stamp_of(&files, "/d/c"), Some(3), "a lower time never lowers the clock");
        }),
        ("set through a link stamps the target", || {
            let files = folder();
            files.write_whole(Path::new("/d/target"), b"x").unwrap();
            files.make_link(Path::new("/d/target"), Path::new("/d/link"));
            files.set_mtime(Path::new("/d/link"), 40);
            assert_eq!(stamp_of(&files, "/d/target"), Some(40), "set through a link stamps the target");
            assert_eq!(stamp_of(&files, "/d/link"), Some(2), "set through a link stamps the target");
        }),
        ("a missing path stamps nothing", || {
            let files = folder();
            files.set_mtime(Path::new("/d/missing"), 9);
            assert_eq!(stamp_of(&files, "/d/missing"), None, "a missing path stamps nothing");
            files.write_whole(Path::new("/d/f"), b"x").unwrap();
            assert_eq!(stamp_of(&files, "/d/f"), Some(1), "a missing path stamps nothing");
        }),
        ("beneath a marked folder panics", || {
            let files = folder();
            files.write_whole(Path::new("/d/m/f"), b"x").unwrap();
            files.set_unreadable(Path::new("/d/m"));
            assert!(std::panic::catch_unwind(|| files.set_mtime(Path::new("/d/m/f"), 9)).is_err());
            assert_eq!(stamp_of(&files, "/d/m/f"), Some(1), "beneath a marked folder panics");
        }),
        ("through a file panics", || {
            let files = folder();
            files.write_whole(Path::new("/d/f"), b"x").unwrap();
            assert!(std::panic::catch_unwind(|| files.set_mtime(Path::new("/d/f/x"), 9)).is_err());
            assert_eq!(stamp_of(&files, "/d/f/x"), None, "through a file panics");
            assert_eq!(stamp_of(&files, "/d/f"), Some(1), "through a file panics");
        }),
        ("through a link loop panics", || {
            let files = folder();
            files.make_link(Path::new("/d/loop"), Path::new("/d/loop"));
            assert!(std::panic::catch_unwind(|| files.set_mtime(Path::new("/d/loop"), 9)).is_err());
            assert_eq!(stamp_of(&files, "/d/loop"), Some(1), "through a link loop panics");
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
