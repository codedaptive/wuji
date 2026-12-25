// codechi:test zit
use crate::support::{blob, op_records, read_file, read_ref, tree_names, write, Fixture};
use snapshot::{folder_saved_state, snapshot_folder};
use std::path::PathBuf;
use wuji_api::{FileSystem, GitObjects};
use wuji_types::{RefusedFile, DEFAULT_SIZE_CAP};

#[test]
fn new_file_over_the_cap_is_reported_but_a_large_changed_head_file_is_kept() {
    let old = vec![b'h'; 17];
    let changed = vec![b'c'; 17];
    let new = vec![b'n'; 17];
    let f = Fixture::new(&[("large-tracked", &old)]);
    write(&f, "large-tracked", &changed);
    write(&f, "large-new", &new);
    let saved = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], 16).unwrap();
    assert!(saved.written);
    assert_eq!(saved.refused, vec![RefusedFile { path: PathBuf::from("large-new"), size: 17, cap: 16 }]);
    assert_eq!(tree_names(&f, &saved.tree), ["large-tracked", "root.txt"]);
    assert_eq!(blob(&f, &saved.tree, "large-tracked"), changed);
    assert_eq!(read_file(&f, "large-tracked"), Some(changed));
    assert_eq!(read_file(&f, "large-new"), Some(new));
    assert_eq!(read_ref(&f, &f.refname), Some(saved.commit));
    assert_eq!(op_records(&f).len(), 2);
}

#[test]
fn default_cap_is_five_mib_and_a_new_file_one_byte_over_it_is_refused() {
    assert_eq!(DEFAULT_SIZE_CAP, 5_242_880);
    let f = Fixture::new(&[]);
    write(&f, "over.bin", &vec![b'x'; 5_242_881]);
    write(&f, "at.bin", &vec![b'y'; 5_242_880]);
    let saved = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    assert!(saved.written);
    assert_eq!(saved.refused, vec![RefusedFile { path: PathBuf::from("over.bin"), size: 5_242_881, cap: 5_242_880 }]);
    assert_eq!(tree_names(&f, &saved.tree), ["at.bin", "root.txt"]);
}

#[test]
fn refused_only_change_is_saved_and_the_unchanged_outcome_still_reports_the_refusal() {
    let f = Fixture::new(&[]);
    let first = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], 16).unwrap();
    let records_before = op_records(&f);
    let new = vec![b'n'; 17];
    write(&f, "refused-only", &new);
    assert!(folder_saved_state(f.git, &*f.files, &f.target, &[], 16).unwrap().saved);
    assert_eq!(op_records(&f), records_before);
    let again = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], 16).unwrap();
    assert!(!again.written);
    assert_eq!(again.commit, first.commit);
    assert_eq!(again.tree, first.tree);
    assert_eq!(again.refused, vec![RefusedFile { path: PathBuf::from("refused-only"), size: 17, cap: 16 }]);
    assert_eq!(tree_names(&f, &again.tree), ["root.txt"]);
    assert_eq!(read_ref(&f, &f.refname), Some(first.commit));
    assert_eq!(op_records(&f), records_before);
    assert_eq!(read_file(&f, "refused-only"), Some(new));
}

#[test]
fn caller_cap_is_inclusive_and_a_refused_name_with_glob_characters_excludes_only_that_path() {
    let f = Fixture::new(&[]);
    write(&f, "at-cap", b"1234567");
    write(&f, "large[1].dat", b"12345678");
    write(&f, "large1.dat", b"keep");
    let saved = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], 7).unwrap();
    assert!(saved.written);
    assert_eq!(saved.refused, vec![RefusedFile { path: PathBuf::from("large[1].dat"), size: 8, cap: 7 }]);
    assert_eq!(tree_names(&f, &saved.tree), ["at-cap", "large1.dat", "root.txt"]);
    assert_eq!(blob(&f, &saved.tree, "at-cap"), b"1234567");
    assert_eq!(blob(&f, &saved.tree, "large1.dat"), b"keep");
    assert_eq!(read_file(&f, "large[1].dat"), Some(b"12345678".to_vec()));
    assert!(folder_saved_state(f.git, &*f.files, &f.target, &[], 7).unwrap().saved);
}

#[test]
fn new_file_that_grows_or_is_renamed_over_the_cap_drops_from_the_next_snapshot() {
    let f = Fixture::new(&[]);
    write(&f, "new.txt", b"abc");
    let first = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], 3).unwrap();
    assert!(first.refused.is_empty());
    assert_eq!(blob(&f, &first.tree, "new.txt"), b"abc");
    write(&f, "new.txt", b"abcd");
    let second = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], 3).unwrap();
    assert!(second.written);
    assert_eq!(second.refused, vec![RefusedFile { path: PathBuf::from("new.txt"), size: 4, cap: 3 }]);
    assert_eq!(tree_names(&f, &second.tree), ["root.txt"]);
    assert_eq!(f.git.commit_info(&second.commit).unwrap().parents, vec![f.head.clone(), first.commit]);
    f.files.rename(&f.top.join("new.txt"), &f.top.join("renamed.txt")).unwrap();
    assert!(folder_saved_state(f.git, &*f.files, &f.target, &[], 3).unwrap().saved);
    let records_before = op_records(&f);
    let third = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], 3).unwrap();
    assert!(!third.written);
    assert_eq!(third.commit, second.commit);
    assert_eq!(third.refused, vec![RefusedFile { path: PathBuf::from("renamed.txt"), size: 4, cap: 3 }]);
    assert_eq!(op_records(&f), records_before);
    assert_eq!(read_file(&f, "renamed.txt"), Some(b"abcd".to_vec()));
    assert_eq!(read_file(&f, "new.txt"), None);
}

#[test]
fn at_zero_cap_an_empty_new_file_is_kept_and_a_nonempty_one_is_refused() {
    let f = Fixture::new(&[]);
    write(&f, "empty", b"");
    write(&f, "nonempty", b"x");
    let saved = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], 0).unwrap();
    assert!(saved.written);
    assert_eq!(saved.refused, vec![RefusedFile { path: PathBuf::from("nonempty"), size: 1, cap: 0 }]);
    assert_eq!(tree_names(&f, &saved.tree), ["empty", "root.txt"]);
    assert_eq!(blob(&f, &saved.tree, "empty"), b"");
    assert_eq!(read_file(&f, "nonempty"), Some(b"x".to_vec()));
}
