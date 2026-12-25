// codechi:test zit
mod mapped;
mod partners;
mod resolve;
mod support;

use wuji_types::{JoinAnswer, MergeTreeOutcome, Receipts};
use oplog_memory::LogMemory;
use std::path::{Path, PathBuf};
use support::*;
use wuji_api::{GitHistory, GitObjects, GitRefs};

fn paths(names: &[&str]) -> Vec<PathBuf> {
    names.iter().map(|name| PathBuf::from(*name)).collect()
}

macro_rules! join_cases {
    ($( $name:ident: ($matches:expr, $mixed:expr, $settled:expr) ),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let f = Fixture::new();
            let log = LogMemory::new(&f.git);
            let base = f.commit(&[(RECEIPT, b"base receipt\n"), ("conflict.txt", b"base\n")], None, "base\n");
            let first_receipt: &[u8] = b"first receipt\n";
            let first = f.commit(&[(RECEIPT, first_receipt), ("first.txt", b"first change\n"),
                ("conflict.txt", if $mixed { b"first\n" } else { b"base\n" })], Some(&base), "first\n");
            let second = f.commit(&[(RECEIPT, b"second receipt\n"), ("second.txt", b"second change\n"),
                ("conflict.txt", if $mixed { b"second\n" } else { b"base\n" })], Some(&base), "second\n");
            f.update(ZONE_REF, &base);
            f.update(FIRST_REF, &first);
            f.update(SECOND_REF, &second);
            let no_match = |_: &Path| false;
            assert!(matches!(f.join(&log, FIRST_REF, &Receipts(&no_match)).answer,
                JoinAnswer::FastForwarded { from, to, .. } if from == base && to == first));
            let matcher = |path: &Path| $matches && path.starts_with("receipts");
            let answer = f.join(&log, SECOND_REF, &Receipts(&matcher));
            assert_eq!(answer.settled, paths($settled));
            if !$matches || $mixed {
                let expected = if $mixed { paths(&["conflict.txt"]) } else { paths(&[RECEIPT]) };
                assert!(matches!(answer.answer, JoinAnswer::Conflicted { files, .. } if files == expected));
            } else {
                assert!(matches!(answer.answer, JoinAnswer::Rebased { .. }));
                assert!(matches!(f.join(&log, SECOND_REF, &Receipts(&no_match)).answer, JoinAnswer::FastForwarded { .. }));
                let tip = f.git.read_ref(ZONE_REF).unwrap().unwrap();
                assert_eq!(f.contents(&tip, RECEIPT), first_receipt);
                assert_eq!(f.git.tree_of(&tip).unwrap(), f.tree(&[(RECEIPT, first_receipt), ("first.txt", b"first change\n"),
                    ("second.txt", b"second change\n"), ("conflict.txt", b"base\n")]));
            }
        }
    )+};
}

join_cases! {
    join_settling_rewrites: (true, false, &["receipts/check.json"]),
    join_settling_no_match: (false, false, &[]),
    join_settling_leaves_other_conflict: (true, true, &["receipts/check.json"]),
}

macro_rules! settle_cases {
    ($( $name:ident: ($onto_files:expr, $folder:expr) ),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let f = Fixture::new();
            let base = f.commit(&[(RECEIPT, b"base\n"), ("keep", b"keep\n")], None, "base\n");
            let onto_files: &[(&str, &[u8])] = $onto_files;
            let onto = f.commit(onto_files, Some(&base), "onto\n");
            let other = f.commit(&[(RECEIPT, b"other\n"), ("keep", b"keep\n")], Some(&base), "other\n");
            let outcome = if $folder {
                MergeTreeOutcome::Conflicted { tree: f.git.tree_of(&other).unwrap(), files: paths(&[RECEIPT]) }
            } else {
                f.git.merge_tree(&onto, None, &onto, &other).unwrap()
            };
            assert!(matches!(&outcome, MergeTreeOutcome::Conflicted { files, .. } if *files == paths(&[RECEIPT])));
            let result = join::settle_receipts(&f.git, &onto, outcome, &Receipts(&receipt)).unwrap();
            if $folder {
                assert_eq!(result.settled, paths(&[]));
                assert_eq!(result.answer, MergeTreeOutcome::Conflicted {
                    tree: f.git.tree_of(&other).unwrap(), files: paths(&[RECEIPT]),
                });
            } else {
                assert_eq!(result.settled, paths(&[RECEIPT]));
                let MergeTreeOutcome::Clean(tree) = result.answer else { panic!("expected clean tree") };
                assert_eq!(tree, f.tree(onto_files));
            }
        }
    )+};
}

settle_cases! {
    settle_receipts_takes_onto: (&[(RECEIPT, b"onto\n"), ("keep", b"keep\n")], false),
    settle_receipts_removes_deleted_onto: (&[("keep", b"keep\n")], false),
    settle_receipts_keeps_conflict_when_onto_holds_a_folder: (&[("receipts/check.json/inner", b"onto\n"), ("keep", b"keep\n")], true),
}
