// codechi:test zut
use super::replay_commit_tests::{commit, tree};
use crate::{settle_receipts, JoinError, Receipts};
use git_memory::GitMemory;
use std::path::PathBuf;
use wuji_types::{GitError, MergeTreeOutcome};

#[test]
fn matched_conflict_reports_onto_commit_read_failure() {
    let git = GitMemory::new("repo");
    let onto = commit(&git, &[], "onto", &[("receipt", "ours")]);
    let conflicted = tree(&git, &[("receipt", "theirs")]);
    let failure = GitError::refusal(vec![], "onto read failed");
    git.fail_once("commit_info", failure.clone());
    let outcome = MergeTreeOutcome::Conflicted { tree: conflicted, files: vec![PathBuf::from("receipt")] };
    assert_eq!(settle_receipts(&git, &onto, outcome, &Receipts(&|_| true)), Err(JoinError::Git(failure)));
}
