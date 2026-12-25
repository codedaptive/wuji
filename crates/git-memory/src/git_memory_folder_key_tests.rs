// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::{GitFolder, GitObjects, GitRepo};
use wuji_types::GitError;

#[test]
fn folder_through_symlink() {
    let (git, files) = TestFiles::repo();
    let top = git.repo();
    let tree = git.tree_of_files(&[]).unwrap();
    let commit = git.commit_tree(&tree, &[], "base", None, None).unwrap();
    git.worktree_add(&top.join("linked"), &commit, Some("topic")).unwrap();
    let door = top.join("door");
    files.make_link(top, &door);
    let missing = door.join("nowhere");
    assert_eq!(git.head(&missing), Err(GitError::refusal(vec![], format!("not a worktree: {}", missing.display()))));
    git.worktree_add(&door.join("other"), &commit, None).unwrap();
    assert!(!git.worktree_list().unwrap().iter().find(|entry| entry.path == top.join("other")).unwrap().prunable);
}
