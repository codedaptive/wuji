// codechi:test rit
use wuji_api::GitFolder;
use crate::fixture::{commit, repo, set_ref, tree};
use crate::support::raw_opts;
use std::{fs, panic::catch_unwind, path::{Path, PathBuf}};
use testkit::raw_git;
use wuji_types::FolderMoveOutcome;

#[test]
fn folder_move_receipts() {
    struct Case {
        name: &'static str,
        matches_receipt: bool,
        other_present: bool,
        outcome: FolderMoveOutcome,
        receipt_remains: bool,
    }
    let cases = [
        Case {
            name: "receipt overwritten", matches_receipt: true, other_present: false,
            outcome: FolderMoveOutcome::Moved, receipt_remains: false,
        },
        Case {
            name: "unmatched file beside it still refused", matches_receipt: true, other_present: true,
            outcome: FolderMoveOutcome::Refused(vec![PathBuf::from("receipts/other.txt")]),
            receipt_remains: false,
        },
        Case {
            name: "empty predicate refuses both", matches_receipt: false, other_present: true,
            outcome: FolderMoveOutcome::Refused(vec![
                PathBuf::from("receipts/G1.json"), PathBuf::from("receipts/other.txt"),
            ]),
            receipt_remains: true,
        },
    ];
    let mut failed = Vec::new();
    for case in cases {
        let name = case.name;
        let result = catch_unwind(|| {
            let r = repo();
            let old_tree = tree(&r.git, &[("keep", b"base\n"), ("work/a", b"work\n")]);
            let new_tree = tree(&r.git, &[
                ("keep", b"base\n"), ("work/a", b"work\n"),
                ("receipts/G1.json", b"new receipt\n"), ("receipts/other.txt", b"new other\n"),
            ]);
            let old_commit = commit(&r.git, &old_tree, &[], "old\n");
            set_ref(&r.git, "refs/heads/main", &old_commit);
            raw_git(&r.path, &["checkout", "--force", "main"], &raw_opts());
            raw_git(&r.path, &["sparse-checkout", "set", "--cone", "work"], &raw_opts());
            fs::create_dir_all(r.path.join("receipts")).unwrap();
            fs::write(r.path.join("receipts/G1.json"), b"stale receipt\n").unwrap();
            if case.other_present {
                fs::write(r.path.join("receipts/other.txt"), b"mine\n").unwrap();
            }
            let before = raw_git(&r.path, &["write-tree"], &raw_opts());
            assert_eq!(std::str::from_utf8(&before.stdout).unwrap().trim(), old_tree.as_str(), "{name}: initial index");
            let answer = r.git.folder_move_with_receipts(&r.path, &old_tree, &new_tree, &|path: &Path| {
                case.matches_receipt && path == Path::new("receipts/G1.json")
            }).unwrap();
            assert_eq!(answer, case.outcome, "{name}");
            let expected_index = if matches!(case.outcome, FolderMoveOutcome::Moved) { &new_tree } else { &old_tree };
            let index = raw_git(&r.path, &["write-tree"], &raw_opts());
            assert_eq!(std::str::from_utf8(&index.stdout).unwrap().trim(), expected_index.as_str(), "{name}: index");
            let receipt = r.path.join("receipts/G1.json");
            if case.receipt_remains {
                assert_eq!(fs::read(receipt).unwrap(), b"stale receipt\n", "{name}");
            } else {
                assert!(!receipt.exists(), "{name}: receipt should be absent outside the sparse paths");
            }
            if case.other_present {
                assert_eq!(fs::read(r.path.join("receipts/other.txt")).unwrap(), b"mine\n", "{name}");
            }
            let head = raw_git(&r.path, &["rev-parse", "HEAD"], &raw_opts());
            assert_eq!(std::str::from_utf8(&head.stdout).unwrap().trim(), old_commit.as_str(), "{name}: HEAD");
            assert_eq!(fs::read(r.path.join("keep")).unwrap(), b"base\n", "{name}: keep");
        });
        if result.is_err() { failed.push(name); }
        else { eprintln!("PASS row: {name}"); }
    }
    assert!(failed.is_empty(), "failed rows: {}", failed.join(", "));
}

#[test]
fn folder_move_removed_receipts() {
    struct Case {
        name: &'static str,
        matches_receipt: bool,
        contents: &'static [u8],
        outcome: FolderMoveOutcome,
    }
    let cases = [
        Case {
            name: "receipt removed by merge", matches_receipt: true, contents: b"stale receipt\n",
            outcome: FolderMoveOutcome::Moved,
        },
        Case {
            name: "non-receipt removed by merge refused", matches_receipt: false, contents: b"stale receipt\n",
            outcome: FolderMoveOutcome::Refused(vec![PathBuf::from("receipts/G1.json")]),
        },
        Case {
            name: "identical receipt removed by merge", matches_receipt: true, contents: b"old receipt\n",
            outcome: FolderMoveOutcome::Moved,
        },
    ];
    let mut failed = Vec::new();
    for case in cases {
        let name = case.name;
        let result = catch_unwind(|| {
            let r = repo();
            let old_tree = tree(&r.git, &[("keep", b"base\n"), ("receipts/G1.json", b"old receipt\n")]);
            let initial_index = tree(&r.git, &[("keep", b"base\n")]);
            let new_tree = tree(&r.git, &[("keep", b"base\n"), ("new", b"new\n")]);
            let old_commit = commit(&r.git, &old_tree, &[], "old\n");
            set_ref(&r.git, "refs/heads/main", &old_commit);
            raw_git(&r.path, &["checkout", "--force", "main"], &raw_opts());
            raw_git(&r.path, &["rm", "--cached", "receipts/G1.json"], &raw_opts());
            fs::write(r.path.join("receipts/G1.json"), case.contents).unwrap();
            let before = raw_git(&r.path, &["write-tree"], &raw_opts());
            assert_eq!(std::str::from_utf8(&before.stdout).unwrap().trim(), initial_index.as_str(), "{name}: initial index");
            let answer = r.git.folder_move_with_receipts(&r.path, &old_tree, &new_tree, &|path: &Path| {
                case.matches_receipt && path == Path::new("receipts/G1.json")
            }).unwrap();
            assert_eq!(answer, case.outcome, "{name}");
            let expected_index = if case.matches_receipt { &new_tree } else { &initial_index };
            let index = raw_git(&r.path, &["write-tree"], &raw_opts());
            assert_eq!(std::str::from_utf8(&index.stdout).unwrap().trim(), expected_index.as_str(), "{name}: index");
            let receipt = r.path.join("receipts/G1.json");
            if case.matches_receipt {
                assert!(!receipt.exists(), "{name}: receipt should be absent");
            } else {
                assert_eq!(fs::read(receipt).unwrap(), case.contents, "{name}: receipt");
            }
            let head = raw_git(&r.path, &["rev-parse", "HEAD"], &raw_opts());
            assert_eq!(std::str::from_utf8(&head.stdout).unwrap().trim(), old_commit.as_str(), "{name}: HEAD");
            assert_eq!(fs::read(r.path.join("keep")).unwrap(), b"base\n", "{name}: keep");
        });
        if result.is_err() { failed.push(name); }
        else { eprintln!("PASS row: {name}"); }
    }
    assert!(failed.is_empty(), "failed rows: {}", failed.join(", "));
}
