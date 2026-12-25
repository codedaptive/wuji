// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::GitFolder;

#[test]
fn tracked_files() {
    let (git, _, dir, tree) = TestFiles::sparse_worktree();
    assert!(git.lock().tracked_files(&dir).unwrap().is_empty());
    git.set_index(&dir, &tree).unwrap();
    assert_eq!(git.lock().tracked_files(&dir).unwrap(),
        ["top", "src/a", "src/deep/c", "src2/b", "other/d"].map(String::from).into());
}
