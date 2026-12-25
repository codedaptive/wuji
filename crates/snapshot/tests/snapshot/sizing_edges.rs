// codechi:test rit
use crate::support::{assert_snapshot_written, blob, op_records, read_file, read_ref, remove, tree_names, write, Fixture};
use git_memory::GitMemory;
use oplog_memory::LogMemory;
use snapshot::{folder_saved_state, snapshot_folder};
use std::{io::ErrorKind, path::{Path, PathBuf}, sync::Arc};
use system_memory::Memory;
use wuji_api::{FileSystem, GitFolder, GitRefs, LogOps};
use wuji_types::{RefusedFile, SnapshotError, DEFAULT_SIZE_CAP};

#[test]
fn a_symlink_loop_over_a_changed_path_is_a_file_size_error_before_commit_ref_or_log_and_retry_keeps_the_work() {
    let f = Fixture::new(&[("changing/file", b"old content\n")]);
    write(&f, "changing/file", b"new preserved content\n");
    let index_before = f.git.index_tree(&f.top).unwrap();
    let backup = PathBuf::from("/wuji-fixture/preserved-directory");
    f.files.rename(&f.top.join("changing"), &backup).unwrap();
    f.files.make_link(Path::new("changing"), &f.top.join("changing"));
    match snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap_err() {
        SnapshotError::FileSize { path, error } => {
            assert_eq!(path, PathBuf::from("changing/file"));
            assert_ne!(error.kind(), ErrorKind::NotFound);
        }
        other => panic!("expected FileSize, got {other:?}"),
    }
    assert!(op_records(&f).is_empty());
    assert_eq!(read_ref(&f, &f.refname), None);
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(f.head.clone()));
    assert_eq!(f.git.index_tree(&f.top).unwrap(), index_before);
    assert_eq!(f.files.read(&backup.join("file")).unwrap(), Some(b"new preserved content\n".to_vec()));
    assert!(f.files.remove_file(&f.top.join("changing")).unwrap());
    f.files.rename(&backup, &f.top.join("changing")).unwrap();
    let saved = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    assert_snapshot_written(&f, &saved, &f.head);
    assert_eq!(blob(&f, &saved.tree, "changing/file"), b"new preserved content\n");
}

#[test]
fn deleted_changed_path_is_not_a_size_refusal_even_at_zero_cap() {
    let f = Fixture::new(&[("gone", b"remove this tracked file\n")]);
    remove(&f, "gone");
    let index_before = f.git.index_tree(&f.top).unwrap();
    let saved = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], 0).unwrap();
    assert_snapshot_written(&f, &saved, &f.head);
    assert!(saved.refused.is_empty());
    assert_eq!(tree_names(&f, &saved.tree), ["root.txt"]);
    assert_eq!(blob(&f, &saved.tree, "root.txt"), b"base\n");
    assert_eq!(read_file(&f, "gone"), None);
    assert_eq!(f.git.index_tree(&f.top).unwrap(), index_before);
    assert!(folder_saved_state(f.git, &*f.files, &f.target, &[], 0).unwrap().saved);
}

#[test]
fn unborn_head_is_named_before_any_snapshot_commit_ref_or_op() {
    let top = PathBuf::from("/wuji-fixture/unborn-folder");
    let files = Arc::new(Memory::new());
    files.write_whole(&top.join("root.txt"), b"base\n").unwrap();
    let git = GitMemory::new(&top).with_files(files.clone());
    let log = LogMemory::new(&git);
    let target = crate::support::fixture_target();
    for error in [
        snapshot_folder(&git, &log, &*files, &target, &[], DEFAULT_SIZE_CAP).unwrap_err(),
        folder_saved_state(&git, &*files, &target, &[], DEFAULT_SIZE_CAP).unwrap_err(),
    ] {
        match error {
            SnapshotError::UnbornHead { folder } => assert_eq!(folder, top),
            other => panic!("expected UnbornHead, got {other:?}"),
        }
    }
    assert!(log.read_op_log().unwrap().records.is_empty());
    assert!(git.list_refs("refs/").unwrap().is_empty());
    assert_eq!(files.read(&top.join("root.txt")).unwrap(), Some(b"base\n".to_vec()));
}

#[test]
fn over_cap_file_replacing_a_head_directory_is_refused_without_resurrecting_old_children() {
    let f = Fixture::new(&[("replace/child", b"old child\n"), ("replace/nested/leaf", b"old nested leaf\n")]);
    remove(&f, "replace");
    write(&f, "replace", b"1234");
    let index_before = f.git.index_tree(&f.top).unwrap();
    let saved = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], 3).unwrap();
    assert_snapshot_written(&f, &saved, &f.head);
    assert_eq!(saved.refused, vec![RefusedFile { path: PathBuf::from("replace"), size: 4, cap: 3 }]);
    assert_eq!(tree_names(&f, &saved.tree), ["root.txt"]);
    assert_eq!(read_file(&f, "replace"), Some(b"1234".to_vec()));
    assert_eq!(f.git.index_tree(&f.top).unwrap(), index_before);
    assert!(folder_saved_state(f.git, &*f.files, &f.target, &[], 3).unwrap().saved);
    let records_before = op_records(&f);
    let again = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], 3).unwrap();
    assert!(!again.written);
    assert_eq!(again.commit, saved.commit);
    assert_eq!(again.refused, saved.refused);
    assert_eq!(op_records(&f), records_before);
}

#[test]
fn a_symlink_loop_over_a_changed_path_is_a_file_size_error_from_the_saved_state_too() {
    let f = Fixture::new(&[("changing/file", b"old content\n")]);
    write(&f, "changing/file", b"new content\n");
    let backup = PathBuf::from("/wuji-fixture/preserved-directory");
    f.files.rename(&f.top.join("changing"), &backup).unwrap();
    f.files.make_link(Path::new("changing"), &f.top.join("changing"));
    match folder_saved_state(f.git, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP) {
        Err(SnapshotError::FileSize { path, error }) => {
            assert_eq!(path, PathBuf::from("changing/file"));
            assert_ne!(error.kind(), ErrorKind::NotFound);
        }
        other => panic!("expected FileSize, got {other:?}"),
    }
    assert!(op_records(&f).is_empty());
    assert_eq!(read_ref(&f, &f.refname), None);
}
