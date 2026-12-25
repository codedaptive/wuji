// codechi:test zut
use super::replay_commit_tests::tree;
use crate::write_conflicted_files;
use git_memory::GitMemory;
use std::path::{Path, PathBuf};
use wuji_types::{GitError, JoinRunError};

#[test]
fn blob_write_failure_is_a_git_error() {
    let git = GitMemory::new("repo");
    let tree = tree(&git, &[("file", "contents")]);
    let failure = GitError::refusal(vec![], "write failed");
    git.fail_once("write_blob_paths", failure.clone());
    let result = write_conflicted_files(&git, Path::new("repo"), &tree, vec![PathBuf::from("file")]);
    assert!(matches!(result, Err(JoinRunError::Git(error)) if error == failure));
}
