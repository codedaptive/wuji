// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::{GitFolder, GitObjects, GitRepo};
use wuji_types::GitError;

#[test]
fn toplevel() {
    let (git, files) = TestFiles::repo();
    let top = git.repo();
    let linked = top.join("a/x");
    let tree = git.tree_of_files(&[]).unwrap();
    let commit = git.commit_tree(&tree, &[], "base", None, None).unwrap();
    git.worktree_add(&linked, &commit, None).unwrap();
    let door = top.with_file_name("door");
    files.make_link(top, &door);
    for (folder, expected) in [
        (top.to_owned(), Ok(top.to_owned())),
        (top.join("a"), Ok(top.to_owned())),
        (linked.clone(), Ok(linked.clone())),
        (linked.join("sub"), Ok(linked.clone())),
        (door.join("a/x"), Ok(linked.clone())),
        (top.with_file_name("elsewhere"), Err(GitError {
            args: vec!["rev-parse".into(), "--show-toplevel".into()],
            code: Some(128),
            stderr: "fatal: not a git repository".into(),
        })),
    ] {
        assert_eq!(git.at(&folder).toplevel(), expected, "{folder:?}");
    }
}
