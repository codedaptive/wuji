// codechi:test rit
//! settle_in: each row a merge outcome, what tree_with_paths_answered answers, and the settled answer and the git
//! calls made. The matcher matches every path under `receipts/`.

use crate::fake_call::FakeCall;
use crate::receipts::Receipts;
use crate::replay_git_fake::ReplayGitFake;
use crate::settle_in::settle_in;
use crate::settled::Settled;
use crate::JoinError;
use gitio::{
    CommitInfo, GitError, MergeTreeOutcome, Oid, Person, TreeWithPathsAnswerError, TreeWithPathsRefusal,
};
use std::path::{Path, PathBuf};

const ONTO: &str = "1111111111111111111111111111111111111111";
const ONTO_TREE: &str = "2222222222222222222222222222222222222222";
const TREE: &str = "3333333333333333333333333333333333333333";
const SETTLED: &str = "4444444444444444444444444444444444444444";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn paths(names: &[&str]) -> Vec<PathBuf> {
    names.iter().map(PathBuf::from).collect()
}

fn conflicted(tree: &str, files: &[&str]) -> MergeTreeOutcome {
    MergeTreeOutcome::Conflicted { tree: oid(tree), files: paths(files) }
}

/// The calls a settle of `matched` makes: onto's tree, then one tree_with_paths_answered of TREE from ONTO_TREE.
fn settle_calls(matched: &[&str]) -> Vec<FakeCall> {
    vec![
        FakeCall::CommitInfo(oid(ONTO)),
        FakeCall::TreeWithPaths { base: oid(TREE), from: oid(ONTO_TREE), paths: paths(matched) },
    ]
}

fn git_error() -> GitError {
    GitError { args: vec!["read-tree".to_string()], code: Some(128), stderr: "fatal: bad tree\n".to_string() }
}

type Row = (
    &'static str,
    MergeTreeOutcome,
    Option<Result<Oid, TreeWithPathsAnswerError>>,
    Result<Settled<MergeTreeOutcome>, JoinError>,
    Vec<FakeCall>,
);

#[test]
fn settle_in_takes_matched_conflicted_paths_from_onto() {
    let rows: Vec<Row> = vec![
        (
            "a matched path is settled",
            conflicted(TREE, &["receipts/one.json"]),
            Some(Ok(oid(SETTLED))),
            Ok(Settled { answer: MergeTreeOutcome::Clean(oid(SETTLED)), settled: paths(&["receipts/one.json"]) }),
            settle_calls(&["receipts/one.json"]),
        ),
        (
            "no matched path: unchanged and no git call",
            conflicted(TREE, &["src/a.rs", "b.txt"]),
            None,
            Ok(Settled { answer: conflicted(TREE, &["src/a.rs", "b.txt"]), settled: Vec::new() }),
            Vec::new(),
        ),
        (
            "a clean merge: unchanged and no git call",
            MergeTreeOutcome::Clean(oid(TREE)),
            None,
            Ok(Settled { answer: MergeTreeOutcome::Clean(oid(TREE)), settled: Vec::new() }),
            Vec::new(),
        ),
        (
            "a path onto has no entry for is still passed and listed settled",
            conflicted(TREE, &["receipts/added-on-theirs.json"]),
            Some(Ok(oid(SETTLED))),
            Ok(Settled {
                answer: MergeTreeOutcome::Clean(oid(SETTLED)),
                settled: paths(&["receipts/added-on-theirs.json"]),
            }),
            settle_calls(&["receipts/added-on-theirs.json"]),
        ),
        (
            "rename/rename: the source and both targets settled",
            conflicted(TREE, &["receipts/check.json", "receipts/one.json", "receipts/two.json"]),
            Some(Ok(oid(SETTLED))),
            Ok(Settled {
                answer: MergeTreeOutcome::Clean(oid(SETTLED)),
                settled: paths(&["receipts/check.json", "receipts/one.json", "receipts/two.json"]),
            }),
            settle_calls(&["receipts/check.json", "receipts/one.json", "receipts/two.json"]),
        ),
        (
            "all settled is Clean",
            conflicted(TREE, &["receipts/a.json", "receipts/b.json"]),
            Some(Ok(oid(SETTLED))),
            Ok(Settled {
                answer: MergeTreeOutcome::Clean(oid(SETTLED)),
                settled: paths(&["receipts/a.json", "receipts/b.json"]),
            }),
            settle_calls(&["receipts/a.json", "receipts/b.json"]),
        ),
        (
            "some left is Conflicted with only those, on the settled tree",
            conflicted(TREE, &["src/a.rs", "receipts/one.json", "b.txt"]),
            Some(Ok(oid(SETTLED))),
            Ok(Settled { answer: conflicted(SETTLED, &["src/a.rs", "b.txt"]), settled: paths(&["receipts/one.json"]) }),
            settle_calls(&["receipts/one.json"]),
        ),
        (
            "refused: unchanged, nothing settled",
            conflicted(TREE, &["receipts/one.json", "src/a.rs"]),
            Some(Err(TreeWithPathsAnswerError::Refused(TreeWithPathsRefusal::FolderInFrom {
                path: PathBuf::from("receipts/one.json"),
            }))),
            Ok(Settled { answer: conflicted(TREE, &["receipts/one.json", "src/a.rs"]), settled: Vec::new() }),
            settle_calls(&["receipts/one.json"]),
        ),
        (
            "unreadable: unchanged, nothing settled",
            conflicted(TREE, &["receipts/one.json"]),
            Some(Err(TreeWithPathsAnswerError::Unreadable { message: "write-tree answered no tree id".to_string() })),
            Ok(Settled { answer: conflicted(TREE, &["receipts/one.json"]), settled: Vec::new() }),
            settle_calls(&["receipts/one.json"]),
        ),
        (
            "a git failure is Git",
            conflicted(TREE, &["receipts/one.json"]),
            Some(Err(TreeWithPathsAnswerError::Git(git_error()))),
            Err(JoinError::Git(GitError {
                args: vec!["read-tree".to_string()],
                code: Some(128),
                stderr: "fatal: bad tree\n".to_string(),
            })),
            settle_calls(&["receipts/one.json"]),
        ),
    ];
    for (name, outcome, answered, want, want_calls) in rows {
        let mut git = ReplayGitFake { tree_with_paths: answered, ..ReplayGitFake::default() };
        let author = Person { name: "Bo".to_string(), email: "bo@example.com".to_string(), date: None };
        let info = CommitInfo { tree: oid(ONTO_TREE), parents: Vec::new(), author, message: "onto\n".to_string() };
        git.commits.insert(oid(ONTO), info);
        let receipts = Receipts(&|path: &Path| path.starts_with("receipts"));
        assert_eq!(settle_in(&git, &oid(ONTO), outcome, &receipts), want, "{name}");
        assert_eq!(*git.calls.borrow(), want_calls, "{name}");
    }
}
