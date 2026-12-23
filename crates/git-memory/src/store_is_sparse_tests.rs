// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::{GitFolder, GitRepo};

#[test]
fn is_sparse() {
    let (git, _) = TestFiles::repo();
    assert!(!git.is_sparse(git.repo()).unwrap());
    git.sparse_set(git.repo(), &[]).unwrap();
    assert!(git.is_sparse(git.repo()).unwrap());
}
