// codechi:test zut
use crate::test_files::TestFiles;
use std::path::PathBuf;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs, GitRepo};
use wuji_types::{GitError, RefUpdate, StatusPaths};

#[test]
fn worktree_fill() {
    let (git, files) = TestFiles::repo();
    let root = git.repo();
    git.worktree_fill(root).unwrap();
    assert_eq!(files.list(root).unwrap(), Some(vec![]));
    let blob = git.write_blob(b"base").unwrap();
    let tree = git.tree_of_files(&[("src/a".into(), blob.clone()), ("src2/b".into(), blob)]).unwrap();
    let commit = git.commit_tree(&tree, &[], "base", None, None).unwrap();
    git.update_refs(&[RefUpdate { refname: "refs/heads/main".into(), old: None, new: commit }]).unwrap();
    git.sparse_set(root, &["src".into()]).unwrap();
    for edit in [None, Some(b"edited")] {
        if let Some(bytes) = edit {
            files.write_whole(&root.join("src/a"), bytes).unwrap();
        }
        git.worktree_fill(root).unwrap();
        assert_eq!(files.read(&root.join("src/a")).unwrap(), Some(b"base".to_vec()));
        assert_eq!(files.read(&root.join("src2/b")).unwrap(), Some(b"base".to_vec()));
        assert!(git.is_sparse(root).unwrap());
        assert_eq!(git.sparse_list(root).unwrap(), [PathBuf::from("src")]);
        assert_eq!(git.index_tree(root).unwrap(), tree);
        assert_eq!(git.status_paths(root).unwrap(), StatusPaths::default());
    }
    git.zero_head(root).unwrap();
    assert_eq!(git.worktree_fill(root), Err(GitError {
        args: ["read-tree", "--reset", "--no-sparse-checkout", "HEAD"].map(String::from).into(),
        code: Some(128), stderr: "fatal: failed to unpack tree object HEAD".into(),
    }), "zero HEAD");
}
