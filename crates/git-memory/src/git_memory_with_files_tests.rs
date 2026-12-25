// codechi:test zut
use crate::GitMemory;
use crate::test_files::TestFiles;
use std::path::Path;
use std::sync::Arc;
use wuji_api::{FileSystem, GitFolder, GitRepo};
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

#[test]
fn with_files_registers_the_top_under_its_real_path() {
    let files = Arc::new(TestFiles::default());
    let real = Path::new("/real/repo");
    files.create_dir_all(real).unwrap();
    files.make_link(Path::new("/real"), Path::new("/door"));
    let git = GitMemory::new("/door/repo").with_files(files);
    assert_eq!(git.repo(), real);
    assert_eq!(git.toplevel().unwrap(), real);
    for folder in ["/real/repo", "/door/repo"] {
        assert_eq!(git.head(Path::new(folder)), Ok((Some("refs/heads/main".into()), None)), "{folder}");
    }
    assert_eq!(git.worktree_list().unwrap()[0].path, real);
}
