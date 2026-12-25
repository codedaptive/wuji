// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::{GitFolder, GitObjects, GitRepo};
use wuji_types::GitError;

#[test]
fn zero_head() {
    for (case, named, index) in [("top", 0, 0), ("linked", 1, 1), ("linked through a symlinked parent", 2, 1)] {
        let (git, files) = TestFiles::repo();
        let top = git.repo();
        let linked = top.with_file_name("linked");
        let tree = git.tree_of_files(&[]).unwrap();
        let commit = git.commit_tree(&tree, &[], "base", None, None).unwrap();
        git.worktree_add(&linked, &commit, Some("topic")).unwrap();
        let door = top.with_file_name("door");
        files.make_link(top.parent().unwrap(), &door);
        let through = door.join("linked");
        let folder = [top, linked.as_path(), through.as_path()][named];
        let mut expected = git.worktree_list().unwrap();
        expected[index].branch = None;
        expected[index].head = None;
        expected[index].detached = true;
        git.zero_head(folder).unwrap();
        assert_eq!(git.head(folder).unwrap_err(), GitError {
            args: ["-c", "diff.autoRefreshIndex=false", "status", "--porcelain=v2", "--branch", "-z",
                "--untracked-files=no", "--no-renames", "--ignore-submodules=all"].map(String::from).into(),
            code: Some(128), stderr: "fatal: bad object HEAD".into(),
        }, "{case}");
        assert_eq!(git.worktree_list().unwrap(), expected, "{case}");
    }
    let (git, _) = TestFiles::repo();
    assert!(git.zero_head(&git.repo().join("missing")).is_err(), "not a worktree");
}
