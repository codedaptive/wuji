// codechi:test zut
use super::replay_commit_tests::{commit, tree};
use crate::resolved_commit_of;
use git_memory::GitMemory;
use wuji_types::{GitError, JoinError};

#[test]
fn commit_read_and_write_failures_are_git_errors() {
    for method in ["commit_info", "commit_tree"] {
        let git = GitMemory::new("repo");
        let source = commit(&git, &[], "source", &[("a", "source")]);
        let tip = commit(&git, &[], "tip", &[("a", "tip")]);
        let resolved = tree(&git, &[("a", "resolved")]);
        let failure = GitError::refusal(vec![], "commit failed");
        git.fail_once(method, failure.clone());
        assert_eq!(resolved_commit_of(&git, &source, &tip, &resolved), Err(JoinError::Git(failure)), "{method}");
    }
}
