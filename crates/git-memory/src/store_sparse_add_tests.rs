// codechi:test zut
use std::path::PathBuf;
use crate::test_files::TestFiles;
use wuji_api::{FileSystem, GitFolder, GitRepo};
use wuji_types::StatusPaths;

#[test]
fn sparse_add_files() {
    let (git, files, dir, tree) = TestFiles::sparse_worktree();
    git.worktree_fill(&dir).unwrap();
    git.sparse_set(&dir, &["src".into()]).unwrap();
    assert_eq!(files.list(&dir.join("src2")).unwrap(), None);
    git.sparse_add(&dir, &["src2".into()]).unwrap();
    let disk = || ["top", "src/a", "src/deep/c", "src2/b", "other/d"]
        .map(|name| files.read(&dir.join(name)).unwrap());
    let bytes = |text: &str| Some(text.as_bytes().to_vec());
    assert_eq!(disk(), [bytes("top\n"), bytes("a\n"), bytes("c\n"), bytes("b\n"), None]);
    assert_eq!(git.index_tree(&dir).unwrap(), tree);
    assert_eq!(git.sparse_list(&dir).unwrap(), [PathBuf::from("src"), PathBuf::from("src2")]);
    assert_eq!(git.status_paths(&dir).unwrap(), StatusPaths::default());
    git.sparse_set(&dir, &["other".into()]).unwrap();
    assert_eq!(disk(), [bytes("top\n"), None, None, None, bytes("d\n")]);
    for name in ["src", "src/deep", "src2"] {
        assert_eq!(files.list(&dir.join(name)).unwrap(), None, "{name}");
    }
    assert_eq!(git.index_tree(&dir).unwrap(), tree);
    assert_eq!(git.sparse_list(&dir).unwrap(), [PathBuf::from("other")]);
    assert_eq!(git.status_paths(&dir).unwrap(), StatusPaths::default());
}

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
