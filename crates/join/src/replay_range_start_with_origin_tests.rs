// codechi:test zut
use super::replay_commit_tests::commit;
use crate::replay_range_start_with_origin::replay_range_start_with_origin;
use git_memory::GitMemory;
use wuji_types::GitError;

#[test]
fn replay_range_start_with_origin_returns_none_for_an_unrelated_zone() {
    let git = GitMemory::new("repo");
    let zone = commit(&git, &[], "zone", &[]);
    let request = commit(&git, &[], "request", &[]);
    assert_eq!(replay_range_start_with_origin(&git, &zone, None, &request, None), Ok(None));
}

#[test]
fn replay_range_start_with_origin_keeps_the_start_for_an_unrelated_origin() {
    let git = GitMemory::new("repo");
    let root = commit(&git, &[], "root", &[]);
    let zone = commit(&git, &[&root], "zone", &[]);
    let request = commit(&git, &[&root], "request", &[]);
    let origin = commit(&git, &[], "origin", &[]);
    assert_eq!(replay_range_start_with_origin(&git, &zone, Some(&origin), &request, None), Ok(Some(root)));
}

#[test]
fn replay_range_start_with_origin_propagates_an_ancestry_failure() {
    let git = GitMemory::new("repo");
    let root = commit(&git, &[], "root", &[]);
    let zone = commit(&git, &[&root], "zone", &[]);
    let request = commit(&git, &[&root], "request", &[]);
    let failure = GitError::refusal(vec![], "ancestry failed");
    git.fail_once("is_ancestor", failure.clone());
    assert_eq!(replay_range_start_with_origin(&git, &zone, None, &request, Some(&root)), Err(failure));
}
