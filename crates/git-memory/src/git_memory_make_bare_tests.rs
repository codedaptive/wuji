// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::{GitFolder, GitObjects, GitRepo};
use wuji_types::GitError;

#[test]
fn make_bare() {
    let (git, _files) = TestFiles::repo();
    let top = git.repo();
    let linked = top.with_file_name("linked");
    let tree = git.tree_of_files(&[]).unwrap();
    let commit = git.commit_tree(&tree, &[], "base", None, None).unwrap();
    git.worktree_add(&linked, &commit, Some("topic")).unwrap();
    let refusal = GitError {
        args: vec!["rev-parse".into(), "--show-toplevel".into()],
        code: Some(128),
        stderr: "fatal: this operation must be run in a work tree".into(),
    };
    let linked_git = git.at(&linked);
    git.make_bare();
    assert_eq!(git.toplevel(), Err(refusal), "top, bare");
    assert_eq!(linked_git.toplevel(), Ok(linked.clone()), "linked, bare");
}
