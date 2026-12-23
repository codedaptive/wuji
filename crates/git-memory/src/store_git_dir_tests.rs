// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::{GitFolder, GitObjects, GitRepo};

#[test]
fn git_dir() {
    let (git, _) = TestFiles::repo();
    let top = git.repo();
    let linked = top.join("a/x");
    let second = top.with_file_name("b/x");
    let tree = git.tree_of_files(&[]).unwrap();
    let commit = git.commit_tree(&tree, &[], "base", None, None).unwrap();
    git.worktree_add(&linked, &commit, None).unwrap();
    git.worktree_add(&second, &commit, None).unwrap();
    for (folder, expected) in [
        (top.to_owned(), Some(top.join(".git"))),
        (linked.clone(), Some(top.join(".git/worktrees/x"))),
        (second, Some(top.join(".git/worktrees/x1"))),
        (top.join("sub/deep"), Some(top.join(".git"))),
        (linked.join("sub"), Some(top.join(".git/worktrees/x"))),
        (top.with_file_name("elsewhere"), None),
    ] {
        let result = git.git_dir(&folder);
        match expected {
            Some(path) => assert_eq!(result.unwrap(), path, "{folder:?}"),
            None => assert!(result.is_err(), "{folder:?}"),
        }
    }
}
