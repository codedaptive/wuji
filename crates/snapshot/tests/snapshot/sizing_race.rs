// codechi:test zit
use crate::support::{assert_snapshot_written, blob, op_records, read_file, read_ref, tree_names, write, FirstEntryHook, Fixture};
use snapshot::{folder_saved_state, snapshot_folder};
use std::path::PathBuf;
use wuji_api::{FileSystem, GitFolder, GitRefs};
use wuji_types::SnapshotError;

fn adds_late_file_on_first_entry(f: &Fixture) -> FirstEntryHook {
    let late = f.top.join("late");
    FirstEntryHook::new(f.files.clone(), move |files| files.write_whole(&late, b"late").unwrap())
}

#[test]
fn a_file_added_between_the_two_tree_builds_is_a_cap_mismatch_naming_it_and_snapshot_folder_writes_nothing() {
    let f = Fixture::new(&[]);
    write(&f, "big", b"1234");
    let index_before = f.git.index_tree(&f.top).unwrap();
    let hook = adds_late_file_on_first_entry(&f);
    match snapshot_folder(f.git, &f.log, &hook, &f.target, &[], 3).unwrap_err() {
        SnapshotError::CapMismatch { paths } => assert_eq!(paths, [PathBuf::from("late")]),
        other => panic!("expected CapMismatch, got {other:?}"),
    }
    assert!(op_records(&f).is_empty());
    assert_eq!(read_ref(&f, &f.refname), None);
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(f.head.clone()));
    assert_eq!(f.git.index_tree(&f.top).unwrap(), index_before);
    assert_eq!(read_file(&f, "big"), Some(b"1234".to_vec()));
    assert_eq!(read_file(&f, "late"), Some(b"late".to_vec()));
}

#[test]
fn a_file_added_between_the_two_tree_builds_is_a_cap_mismatch_from_the_saved_state_too() {
    let f = Fixture::new(&[]);
    write(&f, "big", b"1234");
    let index_before = f.git.index_tree(&f.top).unwrap();
    let hook = adds_late_file_on_first_entry(&f);
    match folder_saved_state(f.git, &hook, &f.target, &[], 3) {
        Err(SnapshotError::CapMismatch { paths }) => assert_eq!(paths, [PathBuf::from("late")]),
        other => panic!("expected CapMismatch, got {other:?}"),
    }
    assert!(op_records(&f).is_empty());
    assert_eq!(read_ref(&f, &f.refname), None);
    assert_eq!(f.git.index_tree(&f.top).unwrap(), index_before);
}

#[test]
fn a_file_that_disappears_before_sizing_keeps_the_bytes_the_tree_captured_and_is_not_refused() {
    let f = Fixture::new(&[]);
    write(&f, "big", b"12345");
    let big = f.top.join("big");
    let hook = FirstEntryHook::new(f.files.clone(), move |files| assert!(files.remove_file(&big).unwrap(), "big was not on disk"));
    let saved = snapshot_folder(f.git, &f.log, &hook, &f.target, &[], 3).unwrap();
    assert_snapshot_written(&f, &saved, &f.head);
    assert!(saved.refused.is_empty());
    assert_eq!(tree_names(&f, &saved.tree), ["big", "root.txt"]);
    assert_eq!(blob(&f, &saved.tree, "big"), b"12345");
    assert_eq!(read_file(&f, "big"), None);
}
