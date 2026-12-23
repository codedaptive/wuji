// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::{FileSystem, GitObjects, GitRepo};

#[test]
fn write_tree() {
    let (git, files) = TestFiles::repo();
    let blob = git.write_blob(b"text").unwrap();
    let tree = git.tree_of_files(&[("a".into(), blob.clone()), ("b".into(), blob)]).unwrap();
    crate::write_tree::write_tree(&git.lock(), files.as_ref(), git.repo(), &tree, Some(&["b".into()])).unwrap();
    assert_eq!(files.read(&git.repo().join("a")).unwrap(), None);
    assert_eq!(files.read(&git.repo().join("b")).unwrap(), Some(b"text".to_vec()));
}
