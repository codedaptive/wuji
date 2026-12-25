// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::{FileSystem, GitObjects, GitRepo};
use wuji_types::TreeEntryKind::{ExecutableFile, File};

#[test]
fn write_tree() {
    let (git, files) = TestFiles::repo();
    let blob = git.write_blob(b"text").unwrap();
    let tree = git.tree_of_entries(&[("a".into(), File, blob.clone()), ("b".into(), ExecutableFile, blob)]).unwrap();
    crate::write_tree::write_tree(&git.lock(), files.as_ref(), git.repo(), &tree).unwrap();
    for (name, runnable) in [("a", cfg!(not(unix))), ("b", true)] {
        let path = git.repo().join(name);
        assert_eq!(files.read(&path).unwrap(), Some(b"text".to_vec()), "{name}");
        assert_eq!(files.runnable(&path), runnable, "{name}");
    }
}
