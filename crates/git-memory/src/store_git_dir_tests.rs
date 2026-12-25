// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRepo};
use wuji_types::GitError;

#[test]
fn git_dir() {
    let (git, files) = TestFiles::repo();
    let top = git.repo();
    let linked = top.join("a/x");
    let second = top.with_file_name("b/x");
    let tree = git.tree_of_files(&[]).unwrap();
    let commit = git.commit_tree(&tree, &[], "base", None, None).unwrap();
    git.worktree_add(&linked, &commit, None).unwrap();
    git.worktree_add(&second, &commit, None).unwrap();
    let elsewhere = top.with_file_name("elsewhere");
    let missing = top.with_file_name("missing");
    files.create_dir_all(&elsewhere).unwrap();
    for (folder, expected) in [
        (top.to_owned(), Ok(top.join(".git"))),
        (linked.clone(), Ok(top.join(".git/worktrees/x"))),
        (second, Ok(top.join(".git/worktrees/x1"))),
        (top.join("sub/deep"), Ok(top.join(".git"))),
        (linked.join("sub"), Ok(top.join(".git/worktrees/x"))),
        (elsewhere.clone(), Err(GitError {
            args: vec!["-C".into(), format!("{}", elsewhere.display())],
            code: Some(128),
            stderr: "fatal: not a git repository".into(),
        })),
        (missing.clone(), Err(GitError {
            args: vec![], code: None, stderr: format!("no folder at {}", missing.display()),
        })),
    ] {
        assert_eq!(git.git_dir(&folder), expected, "{folder:?}");
    }
}

#[test]
fn git_dir_bare() {
    let (git, _) = TestFiles::repo();
    let top = git.repo();
    git.make_bare();
    let linked = top.with_file_name("a/x");
    let tree = git.tree_of_files(&[]).unwrap();
    let commit = git.commit_tree(&tree, &[], "base", None, None).unwrap();
    git.worktree_add(&linked, &commit, None).unwrap();
    for (folder, expected) in [
        (top.to_owned(), top.to_owned()),
        (linked, top.join("worktrees/x")),
    ] {
        assert_eq!(git.git_dir(&folder), Ok(expected), "{folder:?}");
    }
}
