// codechi:test zut
use crate::{test_files::TestFiles, GitMemory};
use std::sync::Arc;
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
    let gone = top.with_file_name("gone/x");
    git.worktree_add(&gone, &commit, None).unwrap();
    assert!(files.remove_tree(&gone).unwrap());
    let elsewhere = top.with_file_name("elsewhere");
    let missing = top.with_file_name("missing");
    let missing_inside = top.join("no-such-folder");
    let file = top.join("file");
    let beneath = file.join("sub");
    let door = top.join("door");
    let dangling = top.join("dangling");
    for folder in [&elsewhere, &top.join("sub/deep"), &linked.join("sub")] {
        files.create_dir_all(folder).unwrap();
    }
    files.write_whole(&file, b"bytes").unwrap();
    files.make_link(&top.join("sub"), &door);
    files.make_link(&missing_inside, &dangling);
    let blind = GitMemory::new(top);
    let missing_top = GitMemory::new(top).with_files(Arc::new(TestFiles::default()));
    for (git, folder, expected) in [
        (&git, top.to_owned(), Ok(top.join(".git"))),
        (&missing_top, top.to_owned(), Err(GitError::no_folder(top))),
        (&git, linked.clone(), Ok(top.join(".git/worktrees/x"))),
        (&git, second, Ok(top.join(".git/worktrees/x1"))),
        (&git, gone.clone(), Err(GitError::no_folder(&gone))),
        (&git, top.join("sub/deep"), Ok(top.join(".git"))),
        (&git, linked.join("sub"), Ok(top.join(".git/worktrees/x"))),
        (&git, door, Ok(top.join(".git"))),
        (&git, file.clone(), Err(GitError::no_folder(&file))),
        (&git, beneath.clone(), Err(GitError::no_folder(&beneath))),
        (&git, dangling.clone(), Err(GitError::no_folder(&dangling))),
        (&blind, missing_inside.clone(), Ok(top.join(".git"))),
        (&git, elsewhere.clone(), Err(GitError {
            args: vec!["-C".into(), format!("{}", elsewhere.display())],
            code: Some(128),
            stderr: "fatal: not a git repository".into(),
        })),
        (&git, missing.clone(), Err(GitError {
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
