// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::GitObjects;

#[test]
fn blob_bytes() {
    let (git, _) = TestFiles::repo();
    let blob = git.write_blob(b"data").unwrap();
    let tree = git.tree_of_files(&[]).unwrap();
    let store = git.lock();
    assert_eq!(store.blob_bytes(&blob).unwrap(), b"data");
    let error = store.blob_bytes(&tree).unwrap_err();
    assert_eq!(error.stderr, "not a blob: 4b825dc642cb6eb9a060e54bf8d69288fbee4904");
    assert_eq!(error.code, None);
}
