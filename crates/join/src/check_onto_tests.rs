// codechi:test zut
use super::replay_commit_tests::commit;
use crate::check_onto::check_onto;
use crate::JoinError;
use git_memory::GitMemory;
use wuji_types::{GitError, Oid};

#[test]
fn present_onto_is_ok() {
    let git = GitMemory::new("repo");
    let onto = commit(&git, &[], "onto", &[]);
    assert_eq!(check_onto(&git, &onto), Ok(()));
}

#[test]
fn absent_onto_is_refused_naming_it() {
    let git = GitMemory::new("repo");
    let onto = Oid::parse(&"1".repeat(40)).unwrap();
    assert_eq!(check_onto(&git, &onto), Err(JoinError::OntoMissing(onto)));
}

#[test]
fn failed_rev_parse_passes_through_as_git() {
    let git = GitMemory::new("repo");
    let onto = commit(&git, &[], "onto", &[]);
    let error = GitError::refusal(vec![], "bad ref");
    git.fail_once("rev_parse", error.clone());
    assert_eq!(check_onto(&git, &onto), Err(JoinError::Git(error)));
}
