// codechi:test zit
use super::attempt_support::{try_ref, Attempts};
use crate::support::{folder_log, set_ref, setup, Fixture};
use crate::FOLDERS_WAIT;
use folders::make::read_folder_record;
use folders::{make_attempts_waiting, make_request_folder_waiting, make_zone_folder_waiting, need_waiting};
use wuji_types::{FolderError, FolderKind, RemakeStopped};
use std::path::{Path, PathBuf};
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs, GitRepo};

fn zone_red() -> (Fixture, PathBuf) {
    let f = Fixture::new();
    set_ref(f.git, "refs/heads/zone/red", None, &f.head);
    let path = f.top.join("folder");
    (f, path)
}

fn paths(given: &[&str]) -> Vec<String> { given.iter().map(|path| (*path).into()).collect() }

fn assert_cone(f: &Fixture, folder: &Path, list: &[&str]) {
    assert_eq!(f.git.sparse_list(folder).unwrap(), list.iter().map(|path| PathBuf::from(*path)).collect::<Vec<_>>());
    let status = f.git.status_paths(folder).unwrap();
    assert!(status.changed.is_empty() && status.untracked.is_empty(), "{status:?}");
}

fn present(f: &Fixture, folder: &Path, name: &str) -> bool {
    f.files.entry(&folder.join(name)).unwrap().is_some()
}

#[test]
fn a_request_folder_with_a_top_level_file_and_a_folder_refills_on_repeat_with_only_the_folder_in_its_cone() {
    let (f, path) = zone_red();
    let s = setup(&f, &path);
    let given = paths(&["Cargo.toml", "kit/zone"]);
    let made = make_request_folder_waiting(&s, folder_log!(f), "red", "one", &given, FOLDERS_WAIT).unwrap();
    let again = make_request_folder_waiting(&s, folder_log!(f), "red", "one", &given, FOLDERS_WAIT).unwrap();
    assert_eq!(again, made);
    assert_eq!(again.work_order_paths, ["Cargo.toml", "kit/zone"]);
    assert_cone(&f, &path, &["kit/zone"]);
    assert!(present(&f, &path, "Cargo.toml"));
    assert!(present(&f, &path, "kit/zone/file"));
    assert!(!present(&f, &path, "other"));
}

#[test]
fn a_zone_folder_with_two_top_level_files_and_a_folder_refills_on_repeat_with_only_the_folder_in_its_cone() {
    let f = Fixture::new();
    let path = f.top.join("folder");
    let s = setup(&f, &path);
    let given = paths(&["Cargo.toml", "README", "kit/zone"]);
    let made = make_zone_folder_waiting(&s, folder_log!(f), "red", &given, Some(&f.head), FOLDERS_WAIT).unwrap();
    let again = make_zone_folder_waiting(&s, folder_log!(f), "red", &given, Some(&f.head), FOLDERS_WAIT).unwrap();
    assert_eq!(again, made);
    assert_eq!(again.work_order_paths, ["Cargo.toml", "README", "kit/zone"]);
    assert_cone(&f, &path, &["kit/zone"]);
    assert!(present(&f, &path, "Cargo.toml"));
    assert!(present(&f, &path, "README"));
    assert!(present(&f, &path, "kit/zone/file"));
    assert!(!present(&f, &path, "other"));
}

#[test]
fn a_request_with_only_top_level_files_made_through_the_make_path_has_its_record_an_empty_cone_and_the_top_level_files_alone() {
    let (f, path) = zone_red();
    let given = paths(&["Cargo.toml", "README"]);
    let made = make_request_folder_waiting(&setup(&f, &path), folder_log!(f), "red", "one", &given, FOLDERS_WAIT).unwrap();
    let git_dir = f.git.git_dir(&path).unwrap();
    assert_eq!(read_folder_record(&*f.files, &git_dir).unwrap(), Some(made.clone()));
    assert_eq!(made.kind, FolderKind::Request);
    assert_eq!(made.work_order_paths, ["Cargo.toml", "README"]);
    assert!(made.needed_paths.is_empty());
    assert_cone(&f, &path, &[]);
    assert!(present(&f, &path, "Cargo.toml"));
    assert!(present(&f, &path, "README"));
    for name in ["kit", "needed", "other"] {
        assert!(!present(&f, &path, name), "{name}");
    }
}

#[test]
fn need_of_a_top_level_file_is_recorded_but_leaves_the_cone_and_a_later_need_and_repeat_make_still_work() {
    let (f, path) = zone_red();
    let s = setup(&f, &path);
    let given = paths(&["Cargo.toml", "kit/zone"]);
    make_request_folder_waiting(&s, folder_log!(f), "red", "one", &given, FOLDERS_WAIT).unwrap();
    let root = need_waiting(f.git, folder_log!(f), &*f.files, &path, &["Cargo.toml".into()], "test-actor", FOLDERS_WAIT).unwrap().record;
    assert_eq!(root.needed_paths, ["Cargo.toml"]);
    assert_cone(&f, &path, &["kit/zone"]);
    let record = need_waiting(f.git, folder_log!(f), &*f.files, &path, &["needed".into()], "test-actor", FOLDERS_WAIT).unwrap().record;
    assert_eq!(record.needed_paths, ["Cargo.toml", "needed"]);
    assert_cone(&f, &path, &["kit/zone", "needed"]);
    assert!(present(&f, &path, "needed/file"));
    assert_eq!(make_request_folder_waiting(&s, folder_log!(f), "red", "one", &given, FOLDERS_WAIT).unwrap(), record);
    assert_cone(&f, &path, &["kit/zone", "needed"]);
}

#[test]
fn remake_of_an_orphan_whose_record_has_a_top_level_file_and_a_folder_remakes_it_with_nothing_outside_its_cone_deleted() {
    let a = Attempts::new();
    make_attempts_waiting(&setup(&a.f, &a.dir), folder_log!(a.f), "red", "one", &paths(&["Cargo.toml", "kit/zone"]), 1, FOLDERS_WAIT).unwrap();
    let snap = a.trysnap(1, true);
    a.orphan(1);
    assert_eq!(a.remake().unwrap(), vec![a.folder(1)]);
    assert!(a.f.git.read_ref(&try_ref(1)).unwrap().is_some());
    assert_eq!(a.f.git.index_tree(&a.folder(1)).unwrap(), a.f.git.tree_of(&snap).unwrap());
    assert_cone(&a.f, &a.folder(1), &["kit/zone"]);
    assert!(present(&a.f, &a.folder(1), "kit/zone/saved-1"));
}

#[test]
fn remake_of_an_orphan_whose_record_has_only_top_level_files_remakes_it_with_only_the_top_level_files_checked_out() {
    let a = Attempts::new();
    make_attempts_waiting(&setup(&a.f, &a.dir), folder_log!(a.f), "red", "one", &paths(&["Cargo.toml"]), 1, FOLDERS_WAIT).unwrap();
    let snap = a.trysnap(1, false);
    a.orphan(1);
    assert_eq!(a.remake().unwrap(), vec![a.folder(1)]);
    assert!(a.f.git.read_ref(&try_ref(1)).unwrap().is_some());
    assert_eq!(a.f.git.index_tree(&a.folder(1)).unwrap(), a.f.git.tree_of(&snap).unwrap());
    assert_cone(&a.f, &a.folder(1), &[]);
    assert!(present(&a.f, &a.folder(1), "Cargo.toml"));
    assert!(present(&a.f, &a.folder(1), "README"));
    assert!(!present(&a.f, &a.folder(1), "kit"));
}

#[test]
fn remake_of_a_root_only_orphan_whose_folder_is_not_sparse_fails_as_git_with_nothing_changed() {
    assert_not_sparse_orphan_fails_as_git_with_nothing_changed(&["Cargo.toml"]);
}

#[test]
fn remake_of_an_orphan_with_a_folder_in_its_cone_whose_folder_is_not_sparse_fails_as_git_with_nothing_changed() {
    assert_not_sparse_orphan_fails_as_git_with_nothing_changed(&["Cargo.toml", "kit/zone"]);
}

fn assert_not_sparse_orphan_fails_as_git_with_nothing_changed(given: &[&str]) {
    let a = Attempts::new();
    make_attempts_waiting(&setup(&a.f, &a.dir), folder_log!(a.f), "red", "one", &paths(given), 1, FOLDERS_WAIT).unwrap();
    a.trysnap(1, false);
    a.orphan(1);
    a.f.git.sparse_off(&a.folder(1)).unwrap();
    assert_eq!(a.f.files.read(&a.folder(1).join("kit/dependency/file")).unwrap().unwrap(), b"dependency\n");
    let before = a.state();
    let index = a.f.git.index_tree(&a.folder(1)).unwrap();
    match a.remake() {
        Err(RemakeStopped { remade, error: FolderError::Git(_) }) => assert!(remade.is_empty()),
        other => panic!("expected Git, got {other:?}"),
    }
    assert_eq!(a.f.git.read_ref(&try_ref(1)).unwrap(), None);
    assert_eq!(a.f.git.index_tree(&a.folder(1)).unwrap(), index);
    assert_eq!(a.state(), before);
}
