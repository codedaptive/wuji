// codechi:test zut
use crate::{test_files::TestFiles, GitMemory};
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRepo};
use wuji_types::Worktree;

#[test]
fn worktree_list() {
    let (git, files) = TestFiles::repo();
    let top = git.repo();
    let first = top.with_file_name("alpha");
    let last = top.join("nested/zeta");
    let tree = git.tree_of_files(&[]).unwrap();
    let commit = git.commit_tree(&tree, &[], "base", None, None).unwrap();
    git.worktree_add(&last, &commit, Some("topic")).unwrap();
    git.worktree_add(&first, &commit, None).unwrap();
    let expected = vec![
        Worktree {
            path: top.to_owned(), head: None, branch: Some("refs/heads/main".into()),
            bare: false, detached: false, prunable: false, admin_dir: None,
        },
        Worktree {
            path: first, head: Some(commit.clone()), branch: None,
            bare: false, detached: true, prunable: false, admin_dir: Some(top.join(".git/worktrees/alpha")),
        },
        Worktree {
            path: last, head: Some(commit), branch: Some("refs/heads/topic".into()),
            bare: false, detached: false, prunable: false, admin_dir: Some(top.join(".git/worktrees/zeta")),
        },
    ];
    assert_eq!(git.worktree_list().unwrap(), expected);
    files.remove_tree(&top.join("nested")).unwrap();
    files.write_whole(&top.join("nested"), b"x").unwrap();
    let mut gone = expected;
    gone[2].prunable = true;
    assert_eq!(git.worktree_list().unwrap(), gone, "a folder the file system answers an error for is prunable");
}

#[test]
fn worktree_list_without_files() {
    assert_eq!(GitMemory::new("repo").worktree_list(), Ok(vec![Worktree {
        path: "repo".into(), head: None, branch: Some("refs/heads/main".into()),
        bare: false, detached: false, prunable: false, admin_dir: None,
    }]));
}

#[test]
fn worktree_list_bare() {
    let (git, _files) = TestFiles::repo();
    let tree = git.tree_of_files(&[]).unwrap();
    let commit = git.commit_tree(&tree, &[], "base", None, None).unwrap();
    git.worktree_add(&git.repo().with_file_name("linked"), &commit, Some("topic")).unwrap();
    let mut expected = git.worktree_list().unwrap();
    assert_eq!(expected.iter().map(|entry| entry.bare).collect::<Vec<_>>(), [false, false]);
    expected[0].bare = true;
    expected[1].admin_dir = Some(git.repo().join("worktrees/linked"));
    git.make_bare();
    assert_eq!(git.worktree_list().unwrap(), expected);
}
