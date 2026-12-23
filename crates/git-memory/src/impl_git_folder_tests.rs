// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::{GitFolder, GitRepo};
use wuji_types::{GitError, IndexTreeError};

#[test]
fn impl_git_folder() {
    let (git, _) = TestFiles::repo();
    let error = GitError::refusal(vec![], "injected");
    git.fail_once("index_tree", error.clone());
    assert_eq!(git.index_tree(git.repo()), Err(IndexTreeError::Git(error)));
}
