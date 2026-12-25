// codechi:test zut
use crate::test_files::TestFiles;
use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::{FsEntryKind, TreeEntryKind::{ExecutableFile, File, Link}};

#[test]
fn write_file() {
    for (kind, runnable) in [(ExecutableFile, true), (File, cfg!(not(unix)))] {
        let files = TestFiles::default();
        let path = Path::new("dir/file");
        crate::write_file::write_file(&files, path, kind, b"bytes").unwrap();
        assert_eq!(files.read(path).unwrap(), Some(b"bytes".to_vec()), "{kind:?}");
        assert_eq!(files.runnable(path), runnable, "{kind:?}");
        files.remove_file(path).unwrap();
        assert_eq!(files.list(Path::new("dir")).unwrap(), Some(vec![]), "{kind:?}");
    }

    let files = TestFiles::default();
    let path = Path::new("dir/link");
    crate::write_file::write_file(&files, path, Link, b"target").unwrap();
    let entry = files.entry(path).unwrap().unwrap();
    assert_eq!(entry.kind, FsEntryKind::Link);
    assert_eq!(entry.target, Some("target".into()));
    assert_eq!(files.read(path).unwrap(), None);
}
