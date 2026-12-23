// codechi:test zut
use super::restore_join_state_tests::recorded_op;
use crate::{check_restore_join_state, JoinRunError};
use git_memory::GitMemory;
use std::path::Path;
use system_memory::Memory;
use wuji_types::GitError;

#[test]
fn missing_git_directory_is_a_git_error() {
    let git = GitMemory::new("/repo");
    let op = recorded_op(&git);
    git.fail_once("git_dir", GitError::refusal(vec![], "cannot locate git directory"));
    let result = check_restore_join_state(&git, &Memory::new(), Path::new("/repo"), &op);
    assert!(matches!(result, Err(JoinRunError::Git(_))));
}
