// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::{GitFolder, GitRepo};
use wuji_types::GitError;

#[test]
fn sparse_list() {
    let (git, _) = TestFiles::repo();
    let dir = git.repo();
    assert_eq!(git.sparse_list(dir).unwrap_err(), GitError {
        args: vec![], code: Some(128), stderr: format!("{} is not sparse", dir.display()),
    });
}
