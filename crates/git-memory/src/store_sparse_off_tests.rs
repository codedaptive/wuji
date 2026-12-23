// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::{GitFolder, GitRepo};

#[test]
fn sparse_off() {
    let (git, _) = TestFiles::repo();
    let dir = git.repo();
    git.sparse_set(dir, &["x".into()]).unwrap();
    git.sparse_off(dir).unwrap();
    assert!(!git.is_sparse(dir).unwrap());
}
