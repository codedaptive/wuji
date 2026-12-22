// codechi:test rit
use crate::fake_call::FakeCall;
use crate::receipts::Receipts;
use crate::replay_git_fake::ReplayGitFake;
use crate::replay_mapped_continued_in::replay_mapped_continued_in;
use crate::{JoinError, MappedCommit, MappedReplay, ReplayResult};
use gitio::{CommitInfo, MergeTreeOutcome, Oid, Person};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::Path;

const ONTO: &str = "1111111111111111111111111111111111111111";
const COMMIT: &str = "2222222222222222222222222222222222222222";
const PARENT: &str = "3333333333333333333333333333333333333333";
const RESOLVED: &str = "4444444444444444444444444444444444444444";
const TIP: &str = "5555555555555555555555555555555555555555";
const NEXT: &str = "6666666666666666666666666666666666666666";
const NEW: &str = "7777777777777777777777777777777777777777";
const COMMIT_TREE: &str = "8888888888888888888888888888888888888888";
const PARENT_TREE: &str = "9999999999999999999999999999999999999999";
const TIP_TREE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const RESOLVED_TREE: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const NEXT_TREE: &str = "cccccccccccccccccccccccccccccccccccccccc";
const MERGED_TREE: &str = "dddddddddddddddddddddddddddddddddddddddd";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn author() -> Person {
    Person { name: "Ana".to_string(), email: "ana@example.com".to_string(), date: Some("1700000000 +0000".to_string()) }
}

fn info(tree: &str, parents: &[&str]) -> CommitInfo {
    CommitInfo { tree: oid(tree), parents: parents.iter().map(|hex| oid(hex)).collect(), author: author(), message: "next\n".to_string() }
}

/// onto present; COMMIT (on PARENT) changed its parent's tree; TIP and RESOLVED with trees `tip_tree` and
/// RESOLVED_TREE; NEXT (on COMMIT) merges clean to MERGED_TREE and commit_tree answers NEW.
fn fake(tip_tree: &str) -> ReplayGitFake {
    let mut git = ReplayGitFake {
        rev_parse: Some(Ok(Some(oid(ONTO)))),
        new_commits: RefCell::new(VecDeque::from([oid(NEW)])),
        ..ReplayGitFake::default()
    };
    git.commits.insert(oid(COMMIT), info(COMMIT_TREE, &[PARENT]));
    git.commits.insert(oid(PARENT), info(PARENT_TREE, &[ONTO]));
    git.commits.insert(oid(TIP), info(tip_tree, &[ONTO]));
    git.commits.insert(oid(RESOLVED), info(RESOLVED_TREE, &[TIP]));
    git.commits.insert(oid(NEXT), info(NEXT_TREE, &[COMMIT]));
    git.merges.insert(oid(NEXT), MergeTreeOutcome::Clean(oid(MERGED_TREE)));
    git
}

fn entry(source: &str, replayed: &str) -> MappedCommit {
    MappedCommit { source: oid(source), replayed: oid(replayed) }
}

#[test]
fn maps_the_conflicted_commit_to_where_the_replay_goes_on_then_the_remaining() {
    let reads = |last: &[&str]| {
        let mut calls = vec![FakeCall::RevParse(ONTO.to_string())];
        calls.extend([COMMIT, RESOLVED, TIP].iter().chain(last).map(|hex| FakeCall::CommitInfo(oid(hex))));
        calls
    };
    let mut next_calls = reads(&[]);
    next_calls.extend([
        FakeCall::CommitInfo(oid(NEXT)),
        FakeCall::MergeTree { attr_source: oid(ONTO), merge_base: Some(oid(COMMIT)), ours: oid(RESOLVED), theirs: oid(NEXT) },
        FakeCall::CommitInfo(oid(RESOLVED)),
        FakeCall::CommitTree { tree: oid(MERGED_TREE), parents: vec![oid(RESOLVED)], message: "next\n".to_string(), author: Some(author()), committer: None },
    ]);
    // (case, running tip's tree, remaining, result, mapped, calls)
    let rows = [
        ("resolved kept", TIP_TREE, vec![], RESOLVED, vec![entry(COMMIT, RESOLVED)], reads(&[])),
        ("resolved emptied", RESOLVED_TREE, vec![], TIP, vec![entry(COMMIT, TIP)], reads(&[PARENT])),
        ("remaining replayed onto resolved", TIP_TREE, vec![oid(NEXT)], NEW, vec![entry(COMMIT, RESOLVED), entry(NEXT, NEW)], next_calls),
    ];
    for (case, tip_tree, remaining, result, mapped, calls) in rows {
        let git = fake(tip_tree);
        let answer = replay_mapped_continued_in(&git, &oid(ONTO), &oid(COMMIT), &oid(RESOLVED), &oid(TIP), &remaining, &Receipts(&|_: &Path| false));
        assert_eq!(answer.map(|settled| settled.answer), Ok(MappedReplay { result: ReplayResult::Clean(oid(result)), mapped }), "{case}");
        assert_eq!(*git.calls.borrow(), calls, "{case}");
    }
}

#[test]
fn refuses_a_missing_onto_first_and_a_root_commit() {
    let missing_onto = ReplayGitFake { rev_parse: Some(Ok(None)), ..fake(TIP_TREE) };
    let mut root = fake(TIP_TREE);
    root.commits.insert(oid(COMMIT), info(COMMIT_TREE, &[]));
    // (case, fake, error, calls)
    let rows = [
        ("onto missing", missing_onto, JoinError::OntoMissing(oid(ONTO)), vec![FakeCall::RevParse(ONTO.to_string())]),
        ("root commit", root, JoinError::RootCommit(oid(COMMIT)), vec![FakeCall::RevParse(ONTO.to_string()), FakeCall::CommitInfo(oid(COMMIT))]),
    ];
    for (case, git, error, calls) in rows {
        let answer = replay_mapped_continued_in(&git, &oid(ONTO), &oid(COMMIT), &oid(RESOLVED), &oid(TIP), &[], &Receipts(&|_: &Path| false));
        assert_eq!(answer.map(|settled| settled.answer), Err(error), "{case}");
        assert_eq!(*git.calls.borrow(), calls, "{case}");
    }
}
