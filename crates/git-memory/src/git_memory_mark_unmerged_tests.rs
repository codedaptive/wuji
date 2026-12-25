// codechi:test zut
use crate::test_files::TestFiles;
use std::path::Path;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRepo};
use wuji_types::{GitError, IndexTreeError, StatusPaths};

#[test]
fn mark_unmerged() {
    let (git, files) = TestFiles::repo();
    let root = git.repo();
    assert!(git.mark_unmerged(&root.join("missing"), &["a"]).is_err(), "not a worktree");
    let base = git.tree_of_files(&[("z".into(), git.write_blob(b"base").unwrap())]).unwrap();
    let target = git.tree_of_files(&[("receipt".into(), git.write_blob(b"new").unwrap())]).unwrap();
    git.set_index(root, &base).unwrap();
    let local = [("z", "base"), ("a", "local"), ("receipt", "keep")];
    for (path, text) in local {
        files.write_whole(&root.join(path), text.as_bytes()).unwrap();
    }
    git.mark_unmerged(root, &["z"]).unwrap();
    git.mark_unmerged(root, &["a", "a"]).unwrap();
    assert_eq!(git.status_paths(root).unwrap(), StatusPaths {
        changed: vec![], untracked: vec!["receipt".into()], conflicted: vec!["a".into(), "z".into()],
    }, "conflicts excluded from changed and untracked");
    let refusal = Err(IndexTreeError::Unmerged { paths: vec!["a".into(), "z".into()] });
    assert_eq!(git.index_tree(root), refusal, "sorted unique paths across marks");
    let result = git.folder_move_with_receipts(root, &base, &target, &|p| p == Path::new("receipt"));
    assert_eq!(result.unwrap_err(), GitError {
        args: ["read-tree", "--no-sparse-checkout", "-n", "-m", "-u", "--end-of-options",
            base.as_str(), target.as_str()].map(String::from).into(),
        code: Some(128), stderr: "fatal: You need to resolve your current index first".into(),
    }, "unmerged before receipt retry");
    for (path, text) in local {
        assert_eq!(files.read(&root.join(path)).unwrap().as_deref(), Some(text.as_bytes()), "preserve {path}");
    }
    assert_eq!(git.index_tree(root), refusal, "move preserves conflicts");
    assert_eq!(git.lock().folder(root).unwrap().index.as_ref(), Some(&base), "move preserves index");
    git.set_index(root, &target).unwrap();
    assert_eq!(git.index_tree(root), Ok(target), "set_index replaces unmerged index");
    assert!(git.status_paths(root).unwrap().conflicted.is_empty(), "set_index clears conflicts");
    let commit = git.commit_tree(&base, &[], "base", None, None).unwrap();
    let linked = root.join("linked");
    git.worktree_add(&linked, &commit, None).unwrap();
    files.make_link(root, &root.join("door"));
    git.mark_unmerged(&root.join("door/linked"), &["z"]).unwrap();
    assert_eq!(git.index_tree(&linked), Err(IndexTreeError::Unmerged { paths: vec!["z".into()] }),
        "through a symlinked parent");
}
