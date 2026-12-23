// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs, GitRepo};
use wuji_types::GitError;

#[test]
fn worktree_remove() {
    let (git, files) = TestFiles::repo();
    let top = git.repo();
    assert_eq!(git.worktree_remove(top, true), Err(GitError {
        args: vec![], code: Some(128), stderr: format!("{} is a main working tree", top.display()),
    }));
    let tree = git.tree_of_files(&[("a".into(), git.write_blob(b"base").unwrap())]).unwrap();
    let commit = git.commit_tree(&tree, &[], "base", None, None).unwrap();
    for (branch, edit) in [("clean", None), ("modified", Some("a")), ("untracked", Some("extra"))] {
        let path = top.join(branch);
        git.worktree_add(&path, &commit, Some(branch)).unwrap();
        if let Some(name) = edit {
            files.write_whole(&path.join(name), b"local").unwrap();
            assert_eq!(git.worktree_remove(&path, false), Err(GitError {
                args: vec![], code: Some(128),
                stderr: format!("{} contains modified or untracked files, use --force to delete it", path.display()),
            }));
            assert_eq!(files.read(&path.join(name)).unwrap(), Some(b"local".to_vec()));
            assert_eq!(git.head(&path).unwrap().1, Some(commit.clone()));
        }
        git.worktree_remove(&path, edit.is_some()).unwrap();
        assert_eq!(git.worktree_list().unwrap().len(), 1);
        assert_eq!(files.entry(&path).unwrap(), None);
        assert_eq!(git.read_ref(&format!("refs/heads/{branch}")).unwrap(), Some(commit.clone()));
        assert_eq!(git.worktree_remove(&path, true).unwrap_err().stderr, format!("not a worktree: {}", path.display()));
    }
}
