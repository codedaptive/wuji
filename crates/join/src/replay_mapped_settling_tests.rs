// codechi:test zut
use super::replay_commit_tests::commit;
use crate::replay_mapped_settling;
use git_memory::GitMemory;
use wuji_types::{GitError, JoinError, Receipts};

#[test]
fn tip_ref_read_failure_is_git() {
    let git = GitMemory::new("repo");
    let base = commit(&git, &[], "base", &[]);
    let error = GitError::refusal(vec![], "cannot read request ref");
    git.fail_once("read_ref", error.clone());
    let result = replay_mapped_settling(&git, &base, "refs/heads/topic", &base, &Receipts(&|_| false));
    assert_eq!(result, Err(JoinError::Git(error)));
}
