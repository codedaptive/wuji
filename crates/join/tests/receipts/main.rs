// codechi:test rit
//! Receipt settlement through join's public interface, with real Git and caller-held locks.
mod support;
mod partners;
mod mapped;
mod resolve;

use gitio::MergeTreeOutcome;
use join::{JoinAnswer, Receipts};
use std::path::{Path, PathBuf};
use support::*;

const BASE_LINES: &[u8] = b"base first\n2\n3\n4\n5\n6\n7\nbase last\n";
const FIRST_LINES: &[u8] = b"first change\n2\n3\n4\n5\n6\n7\nbase last\n";
const SECOND_LINES: &[u8] = b"base first\n2\n3\n4\n5\n6\n7\nsecond change\n";
const MERGED_LINES: &[u8] = b"first change\n2\n3\n4\n5\n6\n7\nsecond change\n";

fn paths(names: &[&str]) -> Vec<PathBuf> {
    names.iter().map(|name| PathBuf::from(*name)).collect()
}

// Each row has its own test invocation and temporary repository.
macro_rules! join_cases {
    ($( $name:ident: ($rename:expr, $matches:expr, $mixed:expr, $settled:expr) ),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let f = Fixture::new();
            let base = f.commit(&[(RECEIPT, b"base receipt\n"), ("lines.txt", BASE_LINES),
                ("conflict.txt", b"base\n")], None, "base\n");
            let first_path = if $rename { "receipts/one.json" } else { RECEIPT };
            let second_path = if $rename { "receipts/two.json" } else { RECEIPT };
            let first_receipt: &[u8] = if $rename { b"base receipt\n" } else { b"first receipt\n" };
            let second_receipt: &[u8] = if $rename { b"base receipt\n" } else { b"second receipt\n" };
            let first = f.commit(&[(first_path, first_receipt), ("lines.txt", FIRST_LINES),
                ("conflict.txt", if $mixed { b"first\n" } else { b"base\n" })], Some(&base), "first\n");
            let second = f.commit(&[(second_path, second_receipt), ("lines.txt", SECOND_LINES),
                ("conflict.txt", if $mixed { b"second\n" } else { b"base\n" })], Some(&base), "second\n");
            f.update(ZONE_REF, &base);
            f.update(FIRST_REF, &first);
            f.update(SECOND_REF, &second);
            f.checkout("request/first");
            assert!(matches!(f.caller(|| join::join(&f.git, &f.repo.path, ZONE, FIRST_REF, ACTOR)),
                JoinAnswer::FastForwarded { from, to, .. } if from == base && to == first));
            f.checkout("request/second");
            let matcher = |path: &Path| $matches && path.starts_with("receipts");
            let answer = f.caller(|| join::join_settling(&f.git, &f.repo.path, ZONE, SECOND_REF, ACTOR, &Receipts(&matcher)));
            assert_eq!(answer.settled, paths($settled));
            if !$matches || $mixed {
                let expected = if $mixed { paths(&["conflict.txt"]) } else { paths(&[RECEIPT]) };
                assert!(matches!(answer.answer, JoinAnswer::Conflicted { files, .. } if files == expected));
            } else {
                assert!(matches!(answer.answer, JoinAnswer::Rebased { .. }));
                assert!(matches!(f.caller(|| join::join(&f.git, &f.repo.path, ZONE, SECOND_REF, ACTOR)),
                    JoinAnswer::FastForwarded { .. }));
                let tip = f.git.read_ref(ZONE_REF).unwrap().unwrap();
                assert_eq!(f.contents(&tip, first_path), first_receipt);
                assert_eq!(f.contents(&tip, "lines.txt"), MERGED_LINES);
                if $rename {
                    assert_eq!(f.names(&tip), b"conflict.txt\nlines.txt\nreceipts/one.json\n");
                }
            }
        }
    )+};
}

join_cases! {
    join_settling_rewrites: (false, true, false, &["receipts/check.json"]),
    join_settling_rename_rename: (true, true, false, &["receipts/check.json", "receipts/one.json", "receipts/two.json"]),
    join_settling_no_match: (false, false, false, &[]),
    join_settling_leaves_other_conflict: (false, true, true, &["receipts/check.json"]),
}

macro_rules! settle_cases {
    ($( $name:ident: $deleted:expr ),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let f = Fixture::new();
            let base = f.commit(&[(RECEIPT, b"base\n"), ("keep", b"keep\n")], None, "base\n");
            let onto_files: &[(&str, &[u8])] = if $deleted {
                &[("keep", b"keep\n")]
            } else {
                &[(RECEIPT, b"onto\n"), ("keep", b"keep\n")]
            };
            let onto = f.commit(onto_files, Some(&base), "onto\n");
            let other = f.commit(&[(RECEIPT, b"other\n"), ("keep", b"keep\n")], Some(&base), "other\n");
            let outcome = f.git.merge_tree(&onto, None, &onto, &other).unwrap();
            assert!(matches!(&outcome, MergeTreeOutcome::Conflicted { files, .. } if *files == paths(&[RECEIPT])));
            let matcher = |path: &Path| path.starts_with("receipts");
            let result = join::settle_receipts(&f.git, &onto, outcome, &Receipts(&matcher)).unwrap();
            assert_eq!(result.settled, paths(&[RECEIPT]));
            let MergeTreeOutcome::Clean(tree) = result.answer else { panic!("expected clean tree") };
            if $deleted {
                assert_eq!(f.names(&tree), b"keep\n");
            } else {
                assert_eq!(f.contents(&tree, RECEIPT), b"onto\n");
                assert_eq!(f.names(&tree), b"keep\nreceipts/check.json\n");
            }
        }
    )+};
}

settle_cases! {
    settle_receipts_takes_onto: false,
    settle_receipts_removes_deleted_onto: true,
}
