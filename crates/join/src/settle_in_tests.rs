// codechi:test zut
use super::replay_commit_tests::{commit, tree};
use crate::settle_in::settle_in;
use crate::settled::Settled;
use crate::{JoinError, Receipts};
use git_memory::GitMemory;
use std::path::PathBuf;
use wuji_types::{GitError, MergeTreeOutcome, Oid};

fn paths(names: &[&str]) -> Vec<PathBuf> {
    names.iter().map(PathBuf::from).collect()
}

fn conflict(tree: &Oid, files: &[&str]) -> MergeTreeOutcome {
    MergeTreeOutcome::Conflicted { tree: tree.clone(), files: paths(files) }
}

#[test]
fn settle_in_takes_matched_conflicted_paths_from_onto() {
    let git = GitMemory::new("repo");
    let one = "receipts/one.json";
    let two = "receipts/two.json";
    let old = "receipts/check.json";
    let added = "receipts/added-on-theirs.json";
    let a = "receipts/a.json";
    let b = "receipts/b.json";
    let onto = commit(&git, &[], "onto", &[(one, "onto"), (a, "1"), (b, "2"), ("other", "ignore")]);
    let folder = commit(&git, &[], "folder", &[("receipts/one.json/child", "nested")]);
    let original = tree(&git, &[(one, "theirs"), ("other", "keep")]);
    let fixed = tree(&git, &[(one, "onto"), ("other", "keep")]);
    let receipts = Receipts(&|path| path.starts_with("receipts"));
    let clean = MergeTreeOutcome::Clean;
    let rows = [
        ("a matched path is settled", &onto, conflict(&original, &[one]), clean(fixed.clone()), vec![one]),
        ("no matched path: unchanged and no git call", &onto, conflict(&original, &["src/a.rs", "b.txt"]),
            conflict(&original, &["src/a.rs", "b.txt"]), vec![]),
        ("a clean merge: unchanged and no git call", &onto, clean(original.clone()), clean(original.clone()), vec![]),
        ("a path onto has no entry for is still passed and listed settled", &onto,
            conflict(&tree(&git, &[(added, "new"), ("other", "keep")]), &[added]),
            clean(tree(&git, &[("other", "keep")])), vec![added]),
        ("rename/rename: the source and both targets settled", &onto,
            conflict(&tree(&git, &[(old, "old"), (two, "other"), ("other", "keep")]), &[old, one, two]),
            clean(fixed.clone()), vec![old, one, two]),
        ("all settled is Clean", &onto, conflict(&tree(&git, &[(a, "x"), (b, "y")]), &[a, b]),
            clean(tree(&git, &[(a, "1"), (b, "2")])), vec![a, b]),
        ("some left is Conflicted with only those, on the settled tree", &onto,
            conflict(&original, &["src/a.rs", one, "b.txt"]), conflict(&fixed, &["src/a.rs", "b.txt"]), vec![one]),
        ("refused: unchanged, nothing settled", &folder, conflict(&original, &[one, "src/a.rs"]),
            conflict(&original, &[one, "src/a.rs"]), vec![]),
    ];
    for (name, target, outcome, answer, matched) in rows {
        assert_eq!(settle_in(&git, target, outcome, &receipts),
            Ok(Settled { answer, settled: paths(&matched) }), "{name}");
    }
    let failure = GitError::refusal(vec![], "bad tree");
    git.fail_once("tree_with_paths_answered", failure.clone());
    assert_eq!(settle_in(&git, &onto, conflict(&original, &[one]), &receipts),
        Err(JoinError::Git(failure)), "a git failure is Git");
}
