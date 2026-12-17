// codechi:test rit

use std::path::{Path, PathBuf};
use std::time::Duration;

use gitio::{Git, Oid};
use oplog::PidProbe;

use super::move_folder_with_receipts;
use crate::make::FolderError;

struct NoProbe;

impl PidProbe for NoProbe {
    fn pid_alive(&self, _: u32) -> bool {
        panic!("unsaved work must be refused before locking")
    }
}

#[test]
fn unsaved_work_is_not_saved_before_any_git_run() {
    let git = Git::new("/nonexistent/wuji-rf4");
    let folder = Path::new("/nonexistent/wuji-rf4/folder");
    let old = Oid::parse("0123456789abcdef0123456789abcdef01234567").unwrap();
    let new = Oid::parse("fedcba9876543210fedcba9876543210fedcba98").unwrap();
    match move_folder_with_receipts(
        &git, folder, &old, &new, false, "agent-a", None, &|_| false, &NoProbe, Duration::ZERO,
    ) {
        Err(FolderError::NotSaved { path }) => {
            assert_eq!(path, PathBuf::from("/nonexistent/wuji-rf4/folder"));
        }
        other => panic!("expected NotSaved, got {other:?}"),
    }
}

#[test]
fn unsaved_work_with_an_index_tree_is_not_saved_before_any_git_run() {
    let git = Git::new("/nonexistent/wuji-rf4b");
    let folder = Path::new("/nonexistent/wuji-rf4b/folder");
    let old = Oid::parse("0123456789abcdef0123456789abcdef01234567").unwrap();
    let new = Oid::parse("fedcba9876543210fedcba9876543210fedcba98").unwrap();
    let tree = Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap();
    match move_folder_with_receipts(
        &git, folder, &old, &new, false, "agent-a", Some(&tree), &|_| false, &NoProbe, Duration::ZERO,
    ) {
        Err(FolderError::NotSaved { path }) => {
            assert_eq!(path, PathBuf::from("/nonexistent/wuji-rf4b/folder"));
        }
        other => panic!("expected NotSaved, got {other:?}"),
    }
}
