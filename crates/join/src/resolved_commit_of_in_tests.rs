// codechi:test zut
use super::replay_commit_tests::{author, commit, tree, MESSAGE};
use crate::resolved_commit_of_in::resolved_commit_of_in;
use crate::JoinError;
use git_memory::GitMemory;
use wuji_api::GitObjects;
use wuji_types::{CommitInfo, GitError, Oid};

fn setup(git: &GitMemory, date: &str) -> (Oid, Oid, Oid) {
    let base = commit(git, &[], "base", &[]);
    let tip = commit(git, &[&base], "tip", &[("x", "ours")]);
    let source = git.commit_tree(&tree(git, &[("x", "theirs")]), &[base], MESSAGE, Some(&author(date)), None).unwrap();
    (source, tip, tree(git, &[("x", "fixed")]))
}

#[test]
fn commits_the_resolved_tree_on_the_replayed_tip_with_message_and_author() {
    let git = GitMemory::new("repo");
    let (source, tip, resolved) = setup(&git, "1700000000 +0530");
    let id = resolved_commit_of_in(&git, &source, &tip, &resolved).unwrap();
    assert_eq!(git.commit_info(&id).unwrap(), CommitInfo {
        tree: resolved, parents: vec![tip], message: MESSAGE.into(), author: author("1700000000 +0530"),
    });
}

#[test]
fn empty_author_date_is_refused_with_no_commit_written() {
    let git = GitMemory::new("repo");
    let (source, tip, resolved) = setup(&git, "");
    git.fail_once("commit_tree", GitError::refusal(vec![], "unexpected write"));
    assert_eq!(resolved_commit_of_in(&git, &source, &tip, &resolved), Err(JoinError::EmptyAuthorDate(source)));
}
