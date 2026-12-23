// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::{GitFolder, GitObjects, GitRepo};
use wuji_types::Oid;

#[test]
fn index_tree() {
    let (git, _) = TestFiles::repo();
    let id = git.index_tree(git.repo()).unwrap();
    assert_eq!(id, Oid::parse("4b825dc642cb6eb9a060e54bf8d69288fbee4904").unwrap());
    assert_eq!(git.object_bytes(&[id]).unwrap(), [Vec::<u8>::new()]);
}
