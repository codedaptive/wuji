// codechi:test zut
use crate::GitMemory;
use crate::test_files::TestFiles;
use wuji_api::{GitFolder, GitRepo};
use wuji_types::GitError;

#[test]
fn git_memory_with_files() {
    let (git, _) = TestFiles::repo();
    let bare = GitMemory::new(git.repo());
    assert!(bare.files.is_none());
    assert_eq!(bare.status_paths(bare.repo()).unwrap_err(),
        GitError::refusal(vec![], "git-memory holds no files: status_paths needs a FileSystem"));
    let other = git.at(&git.repo().join("child"));
    let path = other.repo().join("note");
    git.files("write").unwrap().write_whole(&path, b"shared").unwrap();
    assert_eq!(other.files("read").unwrap().read(&path).unwrap(), Some(b"shared".to_vec()));
}
