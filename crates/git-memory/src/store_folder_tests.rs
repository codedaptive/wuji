// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::{GitFolder, GitRepo};
use wuji_types::GitError;

#[test]
fn folder() {
    let (git, _) = TestFiles::repo();
    let other = git.repo().join("child");
    assert_eq!(git.head(&other).unwrap_err(),
        GitError::refusal(vec![], format!("not a worktree: {}", other.display())));
}
