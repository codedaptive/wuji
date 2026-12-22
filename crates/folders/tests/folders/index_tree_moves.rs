// codechi:test rit
//! Six index-tree move cases, each on its own throwaway repository. move_folder_with_receipts uses
//! gitio's real sparse index and files under the caller's lock, with oplog::recover first.
use super::index_tree_support::{TreeFixture, ADDED, KEEP, RECEIPT, RESOLVED, ZONE};
use super::move_support::assert_step_refused;
use crate::support::{run, write};
use folders::FolderError;
use oplog::HeldLockError;
use std::path::{Path, PathBuf};

const LOCAL_EDIT: &[u8] = b"local edit outside the zone and the resolve\n";

/// The folder after a move to N: N's zone bytes, the resolution, N's added path, and the local edit on KEEP kept
/// and shown as modified.
fn assert_files_at_new(m: &TreeFixture) {
    assert_eq!(m.read(ZONE), b"zone change at new\n");
    assert_eq!(m.read(RESOLVED), b"resolution bytes\n");
    assert_eq!(m.read(ADDED), b"added at new\n");
    assert_eq!(m.read(KEEP), LOCAL_EDIT);
    assert_eq!(m.status(KEEP), b" M kit/zone/keep\n");
}

#[test]
fn after_a_resolve_index_and_files_reach_new_with_other_edits_kept_and_no_op_logged() {
    let m = TreeFixture::new();
    write(&m.folder, KEEP, LOCAL_EDIT);
    m.branch_at_new();
    let log = m.log();
    m.move_with_tree().unwrap();
    assert_files_at_new(&m);
    assert_eq!(m.log(), log, "the branch was already at N: no op");
    assert_eq!(m.branch(), Some(m.new.clone()));
    // The index reaches N's tree.
    assert_eq!(m.index_tree(), m.tree_of(&m.new));
}

/// The plain try is refused and gitio deletes the receipt before the index-tree try, so this shows the move with
/// index tree t reaches N with a receipt in the way, not that the index-tree try itself passes receipts.
#[test]
fn resolved_move_with_receipt_reaches_new_tree() {
    let m = TreeFixture::new();
    write(&m.folder, RECEIPT, b"stale receipt\n");
    m.branch_at_new();
    m.move_with_tree_receipts(&|path: &Path| path.starts_with("kit/zone/receipts")).unwrap();
    assert_eq!(m.read(RECEIPT), b"new receipt\n");
    assert_eq!(m.index_tree(), m.tree_of(&m.new));
}

#[test]
fn a_repeat_after_a_completed_move_finishes_with_no_refusal_and_changes_nothing() {
    let m = TreeFixture::new();
    write(&m.folder, KEEP, LOCAL_EDIT);
    m.branch_at_new();
    let log = m.log();
    m.move_with_tree().unwrap();
    let first = (m.index_tree(), m.read(ZONE), m.read(RESOLVED), m.read(ADDED), m.read(KEEP), m.log());
    m.move_with_tree().unwrap();
    assert_eq!((m.index_tree(), m.read(ZONE), m.read(RESOLVED), m.read(ADDED), m.read(KEEP), m.log()), first);
    assert_files_at_new(&m);
    assert_eq!(m.log(), log);
    assert_eq!(m.branch(), Some(m.new.clone()));
    // The repeat leaves the index at N's tree, not at t.
    assert_eq!(m.index_tree(), m.tree_of(&m.new));
}

#[test]
fn killed_between_set_index_and_the_move_finishes_once_on_repeat() {
    let m = TreeFixture::new();
    write(&m.folder, KEEP, LOCAL_EDIT);
    m.branch_at_new();
    // Simulates the kill point: the earlier run set the folder's index to t and died before the move.
    m.f.git.set_index(&m.folder, &m.tree).unwrap();
    assert_eq!(m.index_tree(), format!("{}\n", m.tree).into_bytes());
    let log = m.log();
    m.move_with_tree().unwrap();
    assert_eq!(m.index_tree(), m.tree_of(&m.new));
    assert_eq!(m.read(RESOLVED), b"resolution bytes\n");
    assert_eq!(m.read(ADDED), b"added at new\n");
    assert_eq!(m.read(KEEP), LOCAL_EDIT);
    assert_eq!(m.status(KEEP), b" M kit/zone/keep\n");
    assert_eq!(m.log(), log);
    // The zone path has N's bytes.
    assert_eq!(m.read(ZONE), b"zone change at new\n");
}

#[test]
fn identical_untracked_file_is_taken_in_on_first_move() {
    let m = TreeFixture::new();
    write(&m.folder, RESOLVED, b"base\n");
    write(&m.folder, ADDED, b"added at new\n");
    super::maintenance_support::caller(&m.f.git, &m.f.common, || {
        folders::move_folder_with_receipts(&m.f.git, &m.folder, &m.old, &m.new, true, "move-test", None, &|_| false, &oplog::KillPidProbe, crate::FOLDERS_WAIT)
    }).unwrap();
    assert_eq!(m.read(ADDED), b"added at new\n");
    assert_eq!(m.status(ADDED), b"");
    assert_eq!(m.index_tree(), m.tree_of(&m.new));
    assert_eq!(m.branch(), Some(m.new.clone()));
    assert_eq!(m.read(ZONE), b"zone change at new\n");
    assert_eq!(m.read(RESOLVED), b"resolution bytes\n");
}

#[test]
fn a_local_edit_is_step_refused_with_the_index_at_t_and_the_branch_unmoved() {
    let m = TreeFixture::new();
    let edit = b"local edit on the zone path\n";
    write(&m.folder, ZONE, edit);
    let start = oplog::read_op_log(&m.f.common).unwrap().records.len();
    let refs = run(&m.f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]);
    let git_dir = m.f.git.git_dir(&m.folder).unwrap();
    let record = std::fs::read(git_dir.join("wuji-folder.json")).unwrap();
    let resolved = m.read(RESOLVED);
    let keep = m.read(KEEP);
    let error = m.move_with_tree().expect_err("an edit on a path the zone changed must refuse");
    let HeldLockError::Work(FolderError::MoveRefused { path, paths }) = error else {
        panic!("expected MoveRefused: {error:?}")
    };
    assert_eq!(path, m.folder);
    assert_eq!(paths, vec![PathBuf::from(ZONE)]);
    assert_eq!(m.index_tree(), format!("{}\n", m.tree).into_bytes());
    assert_eq!(m.read(ZONE), edit);
    assert_eq!(m.read(RESOLVED), resolved);
    assert_eq!(m.read(KEEP), keep);
    assert!(!m.folder.join(ADDED).exists());
    assert_eq!(run(&m.f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]), refs);
    assert_eq!(std::fs::read(git_dir.join("wuji-folder.json")).unwrap(), record);
    assert_step_refused(&oplog::read_op_log(&m.f.common).unwrap().records[start..], &m.old, &m.new,
        &format!("{} was not moved: local changes are in the way at {}; nothing changed", m.folder.display(), ZONE));
    // The branch is not moved from O.
    assert_eq!(m.branch(), Some(m.old.clone()));
}
