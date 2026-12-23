// codechi:test zut
use std::path::PathBuf;
use crate::test_files::TestFiles;
use wuji_api::{GitFolder, GitRepo};

#[test]
fn sparse_add() {
    let (git, _) = TestFiles::repo();
    let dir = git.repo();
    git.sparse_add(dir, &["m".into()]).unwrap();
    for bad in ["", "a/..", "a//b"] {
        assert_eq!(git.sparse_add(dir, &["b".into(), bad.into()]).unwrap_err().code, None);
        assert_eq!(git.sparse_list(dir).unwrap(), [PathBuf::from("m")]);
    }
    git.sparse_add(dir, &["z".into(), "a".into(), "z".into()]).unwrap();
    assert_eq!(git.sparse_list(dir).unwrap(), [PathBuf::from("a"), PathBuf::from("m"), PathBuf::from("z")]);
}
