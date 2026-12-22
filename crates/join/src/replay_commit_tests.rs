// codechi:test rit
use crate::fake_call::FakeCall;
use crate::receipts::Receipts;
use crate::remembering::Remembering;
use crate::replay_commit::replay_commit;
use crate::replay_git_fake::ReplayGitFake;
use crate::settled::Settled;
use crate::step::Step;
use crate::JoinError;
use gitio::{CommitInfo, MergeTreeOutcome, Oid, Person};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};

const ONTO: &str = "1111111111111111111111111111111111111111";
const RUNNING: &str = "2222222222222222222222222222222222222222";
const COMMIT: &str = "3333333333333333333333333333333333333333";
const PARENT: &str = "4444444444444444444444444444444444444444";
const OTHER_PARENT: &str = "5555555555555555555555555555555555555555";
const TREE: &str = "6666666666666666666666666666666666666666";
const NEW: &str = "7777777777777777777777777777777777777777";
const OLD_TREE: &str = "8888888888888888888888888888888888888888";
const RUNNING_TREE: &str = "9999999999999999999999999999999999999999";
const PARENT_TREE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const ONTO_TREE: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const SETTLED_TREE: &str = "cccccccccccccccccccccccccccccccccccccccc";
const MESSAGE: &str = "Fix the parser\n\nWuji-Change-Id: k3x9q2\nWuji-Zone: join\n";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn author(date: &str) -> Person {
    Person { name: "Ana Núñez".to_string(), email: "ana@example.com".to_string(), date: Some(date.to_string()) }
}

fn info(tree: &str, parents: &[&str], date: &str) -> CommitInfo {
    CommitInfo {
        tree: oid(tree),
        parents: parents.iter().map(|hex| oid(hex)).collect(),
        author: author(date),
        message: MESSAGE.to_string(),
    }
}

fn fake(parents: &[&str], merge: Option<MergeTreeOutcome>) -> ReplayGitFake {
    fake_dated(parents, merge, "1700000000 +0530")
}

/// COMMIT (tree OLD_TREE) with `parents`; RUNNING with tree RUNNING_TREE and PARENT with tree PARENT_TREE, so a
/// clean merge to TREE differs from the running tip's tree.
fn fake_dated(parents: &[&str], merge: Option<MergeTreeOutcome>, date: &str) -> ReplayGitFake {
    let mut git = ReplayGitFake { new_commits: RefCell::new(VecDeque::from([oid(NEW)])), ..ReplayGitFake::default() };
    git.commits.insert(oid(COMMIT), info(OLD_TREE, parents, date));
    git.commits.insert(oid(RUNNING), info(RUNNING_TREE, &[ONTO], date));
    git.commits.insert(oid(PARENT), info(PARENT_TREE, &[ONTO], date));
    if let Some(merge) = merge {
        git.merges.insert(oid(COMMIT), merge);
    }
    git
}

fn merge_call() -> FakeCall {
    FakeCall::MergeTree { attr_source: oid(ONTO), merge_base: Some(oid(PARENT)), ours: oid(RUNNING), theirs: oid(COMMIT) }
}

fn commit_call() -> FakeCall {
    FakeCall::CommitTree {
        tree: oid(TREE),
        parents: vec![oid(RUNNING)],
        message: "Fix the parser\n\nWuji-Change-Id: k3x9q2\nWuji-Zone: join\n".to_string(),
        author: Some(Person {
            name: "Ana Núñez".to_string(),
            email: "ana@example.com".to_string(),
            date: Some("1700000000 +0530".to_string()),
        }),
        committer: None,
    }
}

#[test]
fn clean_merges_from_the_parent_and_commits_keeping_message_and_author() {
    let git = fake(&[PARENT], Some(MergeTreeOutcome::Clean(oid(TREE))));
    assert_eq!(replay_commit(&git, &oid(ONTO), &oid(RUNNING), &oid(COMMIT), Remembering::On, &Receipts(&|_: &Path| false)).map(|settled| settled.answer), Ok(Step::Clean(oid(NEW))));
    assert_eq!(
        *git.calls.borrow(),
        vec![FakeCall::CommitInfo(oid(COMMIT)), merge_call(), FakeCall::CommitInfo(oid(RUNNING)), commit_call()]
    );
}

#[test]
fn a_commit_whose_merge_equals_the_running_tree_is_dropped_and_writes_no_commit() {
    let mut git = fake(&[PARENT], Some(MergeTreeOutcome::Clean(oid(TREE))));
    git.commits.insert(oid(RUNNING), info(TREE, &[ONTO], "1700000000 +0530"));
    assert_eq!(replay_commit(&git, &oid(ONTO), &oid(RUNNING), &oid(COMMIT), Remembering::On, &Receipts(&|_: &Path| false)).map(|settled| settled.answer), Ok(Step::Dropped));
    assert_eq!(
        *git.calls.borrow(),
        vec![
            FakeCall::CommitInfo(oid(COMMIT)),
            merge_call(),
            FakeCall::CommitInfo(oid(RUNNING)),
            FakeCall::CommitInfo(oid(PARENT)),
        ]
    );
}

#[test]
fn a_commit_already_empty_at_its_source_is_kept_as_a_new_commit() {
    let mut git = fake(&[PARENT], Some(MergeTreeOutcome::Clean(oid(TREE))));
    git.commits.insert(oid(RUNNING), info(TREE, &[ONTO], "1700000000 +0530"));
    git.commits.insert(oid(PARENT), info(OLD_TREE, &[ONTO], "1700000000 +0530"));
    assert_eq!(replay_commit(&git, &oid(ONTO), &oid(RUNNING), &oid(COMMIT), Remembering::On, &Receipts(&|_: &Path| false)).map(|settled| settled.answer), Ok(Step::Clean(oid(NEW))));
    assert_eq!(
        *git.calls.borrow(),
        vec![
            FakeCall::CommitInfo(oid(COMMIT)),
            merge_call(),
            FakeCall::CommitInfo(oid(RUNNING)),
            FakeCall::CommitInfo(oid(PARENT)),
            commit_call(),
        ]
    );
}

#[test]
fn emptiness_is_judged_against_the_running_tips_tree_not_ontos() {
    let mut git = fake(&[PARENT], Some(MergeTreeOutcome::Clean(oid(TREE))));
    git.commits.insert(oid(RUNNING), info(TREE, &[ONTO], "1700000000 +0530"));
    git.commits.insert(oid(ONTO), info(ONTO_TREE, &[], "1700000000 +0530"));
    assert_eq!(replay_commit(&git, &oid(ONTO), &oid(RUNNING), &oid(COMMIT), Remembering::On, &Receipts(&|_: &Path| false)).map(|settled| settled.answer), Ok(Step::Dropped));
    assert!(!git.calls.borrow().contains(&FakeCall::CommitInfo(oid(ONTO))));
}

/// Remembering On: each conflicted path's key is asked, base side first; the fake has no entry at the parent, so no
/// path has a key, nothing is filled and the merge's tree and files come back unchanged.
#[test]
fn conflicted_with_no_remembered_key_gives_tree_and_files_and_writes_no_commit() {
    let files = vec![PathBuf::from("src/a.rs"), PathBuf::from("b.txt")];
    let git = fake(&[PARENT], Some(MergeTreeOutcome::Conflicted { tree: oid(TREE), files }));
    assert_eq!(
        replay_commit(&git, &oid(ONTO), &oid(RUNNING), &oid(COMMIT), Remembering::On, &Receipts(&|_: &Path| false)).map(|settled| settled.answer),
        Ok(Step::Conflicted { tree: oid(TREE), files: vec![PathBuf::from("src/a.rs"), PathBuf::from("b.txt")] })
    );
    assert_eq!(
        *git.calls.borrow(),
        vec![
            FakeCall::CommitInfo(oid(COMMIT)),
            merge_call(),
            FakeCall::TreeEntryTyped { tree: oid(PARENT), path: PathBuf::from("src/a.rs") },
            FakeCall::TreeEntryTyped { tree: oid(PARENT), path: PathBuf::from("b.txt") },
        ]
    );
}

/// Remembering Off: the conflict is answered straight from the merge, asking no key.
#[test]
fn conflicted_with_remembering_off_asks_no_key() {
    let files = vec![PathBuf::from("src/a.rs"), PathBuf::from("b.txt")];
    let git = fake(&[PARENT], Some(MergeTreeOutcome::Conflicted { tree: oid(TREE), files }));
    assert_eq!(
        replay_commit(&git, &oid(ONTO), &oid(RUNNING), &oid(COMMIT), Remembering::Off, &Receipts(&|_: &Path| false)).map(|settled| settled.answer),
        Ok(Step::Conflicted { tree: oid(TREE), files: vec![PathBuf::from("src/a.rs"), PathBuf::from("b.txt")] })
    );
    assert_eq!(*git.calls.borrow(), vec![FakeCall::CommitInfo(oid(COMMIT)), merge_call()]);
}

#[test]
fn root_commit_is_refused_before_any_merge() {
    let git = fake(&[], None);
    assert_eq!(
        replay_commit(&git, &oid(ONTO), &oid(RUNNING), &oid(COMMIT), Remembering::On, &Receipts(&|_: &Path| false)).map(|settled| settled.answer),
        Err(JoinError::RootCommit(oid(COMMIT)))
    );
    assert_eq!(*git.calls.borrow(), vec![FakeCall::CommitInfo(oid(COMMIT))]);
}

#[test]
fn merge_commit_is_refused_before_any_merge() {
    let git = fake(&[PARENT, OTHER_PARENT], None);
    assert_eq!(
        replay_commit(&git, &oid(ONTO), &oid(RUNNING), &oid(COMMIT), Remembering::On, &Receipts(&|_: &Path| false)).map(|settled| settled.answer),
        Err(JoinError::MergeCommit(oid(COMMIT)))
    );
    assert_eq!(*git.calls.borrow(), vec![FakeCall::CommitInfo(oid(COMMIT))]);
}

#[test]
fn empty_author_date_is_refused_before_any_merge_and_writes_no_commit() {
    let git = fake_dated(&[PARENT], Some(MergeTreeOutcome::Clean(oid(TREE))), "");
    assert_eq!(
        replay_commit(&git, &oid(ONTO), &oid(RUNNING), &oid(COMMIT), Remembering::On, &Receipts(&|_: &Path| false)).map(|settled| settled.answer),
        Err(JoinError::EmptyAuthorDate(oid(COMMIT)))
    );
    assert_eq!(*git.calls.borrow(), vec![FakeCall::CommitInfo(oid(COMMIT))]);
}

/// One row: remembering, the conflicted files, the answer, the calls made.
type SettleRow = (Remembering, Vec<PathBuf>, Result<Settled<Step>, JoinError>, Vec<FakeCall>);

/// Receipts (every path under `receipts/`) settle to the running tip's tree before remembered resolutions: Off with
/// all settled goes on as a clean merge and commits the settled tree; On fills only the paths left, on the settled
/// tree. Each answer lists the settled path.
#[test]
fn receipt_paths_settle_to_the_running_tip_before_remembered_resolutions() {
    let settle_call = FakeCall::TreeWithPaths {
        base: oid(TREE),
        from: oid(RUNNING_TREE),
        paths: vec![PathBuf::from("receipts/one.json")],
    };
    let rows: [SettleRow; 2] = [
        (
            Remembering::Off,
            vec![PathBuf::from("receipts/one.json")],
            Ok(Settled { answer: Step::Clean(oid(NEW)), settled: vec![PathBuf::from("receipts/one.json")] }),
            vec![
                FakeCall::CommitInfo(oid(COMMIT)),
                merge_call(),
                FakeCall::CommitInfo(oid(RUNNING)),
                settle_call.clone(),
                FakeCall::CommitInfo(oid(RUNNING)),
                FakeCall::CommitTree {
                    tree: oid(SETTLED_TREE),
                    parents: vec![oid(RUNNING)],
                    message: "Fix the parser\n\nWuji-Change-Id: k3x9q2\nWuji-Zone: join\n".to_string(),
                    author: Some(Person {
                        name: "Ana Núñez".to_string(),
                        email: "ana@example.com".to_string(),
                        date: Some("1700000000 +0530".to_string()),
                    }),
                    committer: None,
                },
            ],
        ),
        (
            Remembering::On,
            vec![PathBuf::from("src/a.rs"), PathBuf::from("receipts/one.json"), PathBuf::from("b.txt")],
            Ok(Settled {
                answer: Step::Conflicted {
                    tree: oid(SETTLED_TREE),
                    files: vec![PathBuf::from("src/a.rs"), PathBuf::from("b.txt")],
                },
                settled: vec![PathBuf::from("receipts/one.json")],
            }),
            vec![
                FakeCall::CommitInfo(oid(COMMIT)),
                merge_call(),
                FakeCall::CommitInfo(oid(RUNNING)),
                settle_call,
                FakeCall::TreeEntryTyped { tree: oid(PARENT), path: PathBuf::from("src/a.rs") },
                FakeCall::TreeEntryTyped { tree: oid(PARENT), path: PathBuf::from("b.txt") },
            ],
        ),
    ];
    for (remembering, files, want, want_calls) in rows {
        let mut git = fake(&[PARENT], Some(MergeTreeOutcome::Conflicted { tree: oid(TREE), files }));
        git.tree_with_paths = Some(Ok(oid(SETTLED_TREE)));
        let receipts = Receipts(&|path: &Path| path.starts_with("receipts"));
        let got = replay_commit(&git, &oid(ONTO), &oid(RUNNING), &oid(COMMIT), remembering, &receipts);
        assert_eq!(got, want, "{remembering:?}");
        assert_eq!(*git.calls.borrow(), want_calls, "{remembering:?}");
    }
}
