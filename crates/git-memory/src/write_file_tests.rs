// codechi:test zut
use crate::test_files::TestFiles;
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn write_file() {
    let files = TestFiles::default();
    let path = Path::new("dir/file");
    crate::write_file::write_file(&files, path, b"bytes").unwrap();
    assert_eq!(files.read(path).unwrap(), Some(b"bytes".to_vec()));
    files.remove_file(path).unwrap();
    assert_eq!(files.list(Path::new("dir")).unwrap(), Some(vec![]));
}
