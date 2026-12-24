// codechi:test zut
use super::cut_partner_side_tests::set_ref;
use super::replay_commit_tests::{author, commit, tree};
use crate::replay_in::replay_in;
use crate::{JoinError, Receipts, ReplayResult};
use git_memory::GitMemory;
use system_memory::Memory;
use wuji_api::GitObjects;
use wuji_types::{GitError, Oid};

const TIP: &str = "refs/heads/topic";

fn replay(git: &GitMemory, base: &Oid, onto: &Oid) -> Result<ReplayResult, JoinError> {
    replay_in(git, &Memory::new(), base, TIP, onto, &Receipts(&|_| false)).map(|result| result.answer)
}

#[test]
fn missing_onto_is_refused_before_missing_tip() {
    let git = GitMemory::new("repo");
    let base = commit(&git, &[], "base", &[]);
    let missing = Oid::parse(&"3".repeat(40)).unwrap();
    assert_eq!(replay(&git, &base, &missing), Err(JoinError::OntoMissing(missing)));
}

#[test]
fn failed_onto_lookup_passes_through_as_git() {
    let git = GitMemory::new("repo");
    let base = commit(&git, &[], "base", &[]);
    let onto = commit(&git, &[&base], "onto", &[]);
    let error = GitError::refusal(vec![], "bad ref");
    git.fail_once("rev_parse", error.clone());
    assert_eq!(replay(&git, &base, &onto), Err(JoinError::Git(error)));
}

#[test]
fn missing_tip_is_refused_before_any_replay_or_merge() {
    let git = GitMemory::new("repo");
    let base = commit(&git, &[], "base", &[]);
    let onto = commit(&git, &[&base], "onto", &[]);
    assert_eq!(replay(&git, &base, &onto), Err(JoinError::TipMissing(TIP.into())));
}

fn native(source: &[(&str, &str)], expected: &[(&str, &str)]) {
    let git = GitMemory::new("repo");
    let base = commit(&git, &[], "base", &[]);
    let onto = commit(&git, &[&base], "onto", &[("z", "keep")]);
    let committer = author("1700000000 +0530");
    let tip = git.commit_tree(&tree(&git, source), &[base.clone()], "a", None, Some(&committer)).unwrap();
    set_ref(&git, TIP, &tip);
    let result = replay(&git, &base, &onto);
    let new = git.commit_tree(&tree(&git, expected), &[onto], "a", None, Some(&committer)).unwrap();
    assert_eq!(result, Ok(ReplayResult::Clean(new)));
}

#[test]
fn clean_replay_no_empty_commits() {
    native(&[("a", "new")], &[("a", "new"), ("z", "keep")]);
}

#[test]
fn clean_replay_extra_empty_falls_back() {
    let git = GitMemory::new("repo");
    git.keep_emptied();
    let base = commit(&git, &[], "base", &[]);
    let onto = commit(&git, &[&base], "onto", &[("x", "same")]);
    let tip = commit(&git, &[&base], "source", &[("x", "same")]);
    set_ref(&git, TIP, &tip);
    assert_eq!(replay(&git, &base, &onto), Ok(ReplayResult::Clean(onto)));
}

#[test]
fn clean_replay_keeps_already_empty() {
    native(&[], &[("z", "keep")]);
}

#[test]
fn available_and_conflicted_returns_the_fallbacks_conflict() {
    let git = GitMemory::new("repo");
    let base = commit(&git, &[], "base", &[]);
    let onto = commit(&git, &[&base], "onto", &[("x.txt", "ours")]);
    let tip = commit(&git, &[&base], "source", &[("x.txt", "theirs")]);
    set_ref(&git, TIP, &tip);
    assert_eq!(replay(&git, &base, &onto), Ok(ReplayResult::Conflicted {
        commit: tip, replayed_tip: onto, remaining: vec![],
        tree: tree(&git, &[("x.txt", "ours")]), files: vec!["x.txt".into()],
    }));
}
