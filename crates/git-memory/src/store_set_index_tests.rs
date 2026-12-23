// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRepo};
use wuji_types::Oid;

#[test]
fn set_index() {
    let (git, files) = TestFiles::repo();
    let dir = git.repo();
    files.write_whole(&dir.join("a"), b"local").unwrap();
    let tree = git.tree_of_files(&[("a".into(), git.write_blob(b"new").unwrap())]).unwrap();
    let commit = git.commit_tree(&tree, &[], "base", None, None).unwrap();
    for id in [&commit, &tree] {
        git.set_index(dir, id).unwrap();
        assert_eq!(git.index_tree(dir).unwrap(), tree);
    }
    assert!(git.set_index(dir, &Oid::parse("1111111111111111111111111111111111111111").unwrap()).is_err());
    assert_eq!(files.read(&dir.join("a")).unwrap(), Some(b"local".to_vec()));
}
