// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::{GitFolder, GitObjects, GitRepo};

#[test]
fn admin_dir() {
    let (git, _) = TestFiles::repo();
    let top = git.repo();
    let tree = git.tree_of_files(&[]).unwrap();
    let commit = git.commit_tree(&tree, &[], "base", None, None).unwrap();
    for (folder, expected) in [
        ("a/x", top.join(".git/worktrees/x")),
        ("b/x", top.join(".git/worktrees/x1")),
        ("x1", top.join(".git/worktrees/x11")),
        ("d/x", top.join(".git/worktrees/x")),
    ] {
        if folder == "d/x" {
            git.worktree_remove(&top.with_file_name("a/x"), true).unwrap();
        }
        let path = top.with_file_name(folder);
        git.worktree_add(&path, &commit, None).unwrap();
        let listed = git.worktree_list().unwrap();
        let entry = listed.iter().find(|worktree| worktree.path == path).unwrap();
        assert_eq!(entry.admin_dir, Some(expected), "{folder}");
    }
}

#[test]
fn admin_dir_bare() {
    let (git, _) = TestFiles::repo();
    let top = git.repo();
    git.make_bare();
    let tree = git.tree_of_files(&[]).unwrap();
    let commit = git.commit_tree(&tree, &[], "base", None, None).unwrap();
    let path = top.with_file_name("a/x");
    git.worktree_add(&path, &commit, None).unwrap();
    let listed = git.worktree_list().unwrap();
    let entry = listed.iter().find(|worktree| worktree.path == path).unwrap();
    assert_eq!(entry.admin_dir, Some(top.join("worktrees/x")));
}
