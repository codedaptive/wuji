// codechi:test zit
use super::attempt_support::Attempts;
use crate::support::{folder_log, set_ref, setup, write, Fixture};
use crate::{FOLDERS_WAIT, NO_WAIT};
use folders::make::read_folder_record;
use folders::record::record_path;
use folders::{
    make_checkout_folder_waiting, make_request_folder_waiting, make_zone_folder_waiting, narrow_waiting,
    need_checkout_waiting, need_waiting, widen_waiting,
};
use wuji_types::{ConeSet, FolderError, GitError, LockError, LockName, LockRecord};
use std::path::Path;
use wuji_api::{FileSystem, GitFolder, GitRepo};

fn paths(given: &[&str]) -> Vec<String> { given.iter().map(|s| (*s).into()).collect() }

#[test]
fn widen_and_narrow_refuse_a_worktree_with_no_record_as_not_a_folder() {
    let f = Fixture::new();
    let plain = f.top.join("plain");
    f.git.worktree_add(&plain, &f.head, None).unwrap();
    for action in [widen_waiting, narrow_waiting] {
        let result = action(f.git, folder_log!(f), &*f.files, &plain, &paths(&["kit/zone"]), FOLDERS_WAIT);
        assert!(matches!(&result, Err(FolderError::NotAFolder { path, .. }) if *path == plain), "{result:?}");
        assert!(f.files.entry(&plain.join("kit/zone/file")).unwrap().is_none());
    }
}

#[test]
fn widen_and_narrow_under_a_held_folder_lock_are_refused_naming_the_holder_with_the_cone_unchanged() {
    let f = Fixture::new();
    let path = f.top.join("zone");
    make_zone_folder_waiting(&setup(&f, &path), folder_log!(f), "red", &paths(&["kit/zone"]), Some(&f.head), FOLDERS_WAIT).unwrap();
    let held = LockRecord { start: None, pid: 42, host: "other-host".into(), key: "other-checkout".into(), since: 123 };
    f.log.hold_lock(&LockName::Folder("zone".into()), held.clone());
    for action in [widen_waiting, narrow_waiting] {
        let result = action(f.git, folder_log!(f), &*f.files, &path, &paths(&["other"]), NO_WAIT);
        assert!(matches!(&result, Err(FolderError::Lock(LockError::Held { holder, .. })) if *holder == held), "{result:?}");
        assert_eq!(cone(&f, &path), paths(&["kit/zone"]));
        assert!(f.files.entry(&path.join("other/file")).unwrap().is_none());
    }
}

fn cone(f: &Fixture, path: &Path) -> Vec<String> {
    f.git.sparse_list(path).unwrap().iter().map(|entry| entry.to_string_lossy().into_owned()).collect()
}

#[test]
fn request_widen_and_narrow_restore_recorded_cone_and_keep_edits() {
    let f = Fixture::new();
    set_ref(f.git, "refs/heads/zone/red", None, &f.head);
    let path = f.top.join("request");
    make_request_folder_waiting(&setup(&f, &path), folder_log!(f), "red", "one", &paths(&["kit/zone/file", "Cargo.toml"]), FOLDERS_WAIT).unwrap();
    need_waiting(f.git, folder_log!(f), &*f.files, &path, &["needed/file".into()], "test-actor", FOLDERS_WAIT).unwrap();
    let dir = f.git.git_dir(&path).unwrap();
    let record = read_folder_record(&*f.files, &dir).unwrap().unwrap();
    assert_eq!(record.needed_paths, ["needed/file"]);
    let log_file = f.common.join("wuji/needs.jsonl");
    let log = f.files.read(&log_file).unwrap();

    let added = widen_waiting(f.git, folder_log!(f), &*f.files, &path, &paths(&["other/file", "README"]), FOLDERS_WAIT).unwrap();
    assert!(added.changed);
    assert_eq!(added.paths, paths(&["kit/zone", "needed", "other"]));
    assert_eq!(cone(&f, &path), added.paths);
    let index = f.git.index_tree(&path).unwrap();
    let repeated = widen_waiting(f.git, folder_log!(f), &*f.files, &path, &paths(&["other/file"]), FOLDERS_WAIT).unwrap();
    assert!(!repeated.changed);
    assert_eq!(repeated.paths, added.paths);
    assert_eq!(f.git.index_tree(&path).unwrap(), index);

    write(&f, &path, "other/file", b"unsaved edit\n");
    let narrowed = narrow_waiting(f.git, folder_log!(f), &*f.files, &path, &paths(&["kit/dependency"]), FOLDERS_WAIT).unwrap();
    assert!(narrowed.changed);
    assert_eq!(narrowed.paths, paths(&["kit/zone", "needed"]));
    assert_eq!(cone(&f, &path), narrowed.paths);
    assert_eq!(f.files.read(&path.join("other/file")).unwrap().unwrap(), b"unsaved edit\n");
    let index = f.git.index_tree(&path).unwrap();
    let repeated = narrow_waiting(f.git, folder_log!(f), &*f.files, &path, &[], FOLDERS_WAIT).unwrap();
    assert!(!repeated.changed);
    assert_eq!(repeated.paths, narrowed.paths);
    assert_eq!(f.git.index_tree(&path).unwrap(), index);
    assert_eq!(read_folder_record(&*f.files, &dir).unwrap(), Some(record));
    assert_eq!(f.files.read(&log_file).unwrap(), log);
}

fn checkout(f: &Fixture, path: &Path, given: &[&str]) {
    make_checkout_folder_waiting(
        &setup(f, path), folder_log!(f), "refs/heads/main", "refs/heads/fix-a", &paths(given), &f.head, FOLDERS_WAIT,
    ).unwrap();
}

#[test]
fn checkout_widen_and_narrow_restore_the_records_paths() {
    let f = Fixture::new();
    let path = f.top.join("checkout");
    checkout(&f, &path, &["kit/zone/file"]);
    need_checkout_waiting(f.git, folder_log!(f), &*f.files, &path, &paths(&["needed/file"]), FOLDERS_WAIT).unwrap();
    let record_file = record_path(&f.git.git_dir(&path).unwrap());
    let record = f.files.read(&record_file).unwrap();
    let rows: [(&str, bool, &[&str], &[&str], bool); 4] = [
        ("widen adds a path", true, &["other/file", "README"], &["kit/zone", "needed", "other"], true),
        ("widen again", true, &["other/file"], &["kit/zone", "needed", "other"], false),
        ("narrow ignores the caller's paths", false, &["kit/dependency"], &["kit/zone", "needed"], true),
        ("narrow again", false, &[], &["kit/zone", "needed"], false),
    ];
    for (case, widen, given, expected, changed) in rows {
        let result = if widen {
            widen_waiting(f.git, folder_log!(f), &*f.files, &path, &paths(given), FOLDERS_WAIT)
        } else {
            narrow_waiting(f.git, folder_log!(f), &*f.files, &path, &paths(given), FOLDERS_WAIT)
        };
        assert_eq!(result.unwrap(), ConeSet { paths: paths(expected), changed }, "{case}");
        assert_eq!(cone(&f, &path), paths(expected), "{case}");
        assert_eq!(f.files.read(&record_file).unwrap(), record, "{case}");
    }
}

#[test]
fn checkout_narrow_with_a_whole_record_turns_sparse_off() {
    let f = Fixture::new();
    let path = f.top.join("checkout");
    checkout(&f, &path, &["."]);
    f.git.sparse_set(&path, &paths(&["kit/zone"])).unwrap();
    assert!(f.files.entry(&path.join("other/file")).unwrap().is_none());
    for changed in [true, false] {
        let result = narrow_waiting(f.git, folder_log!(f), &*f.files, &path, &[], FOLDERS_WAIT).unwrap();
        assert_eq!(result, ConeSet { paths: paths(&["."]), changed });
        assert!(!f.git.is_sparse(&path).unwrap());
        assert_eq!(f.files.read(&path.join("other/file")).unwrap().unwrap(), b"other\n");
    }
}

#[test]
fn widen_refuses_missing_path_before_adding_any_path() {
    let f = Fixture::new();
    set_ref(f.git, "refs/heads/zone/red", None, &f.head);
    let path = f.top.join("request");
    make_request_folder_waiting(&setup(&f, &path), folder_log!(f), "red", "one", &paths(&["kit/zone"]), FOLDERS_WAIT).unwrap();
    let dir = f.git.git_dir(&path).unwrap();
    let before = f.files.read(&record_path(&dir)).unwrap();
    let index = f.git.index_tree(&path).unwrap();
    let error = widen_waiting(f.git, folder_log!(f), &*f.files, &path, &paths(&["other", "missing/file"]), FOLDERS_WAIT).unwrap_err();
    assert!(matches!(&error, FolderError::Plan(_)), "{error:?}");
    assert!(error.to_string().contains("missing/file"), "{error}");
    assert_eq!(cone(&f, &path), paths(&["kit/zone"]));
    assert_eq!(f.files.read(&record_path(&dir)).unwrap(), before);
    assert_eq!(f.git.index_tree(&path).unwrap(), index);
    assert!(f.files.entry(&path.join("other/file")).unwrap().is_none());
}

#[test]
fn attempt_refuses_widen_and_narrow_without_changes() {
    let a = Attempts::with(1);
    let path = a.folder(1);
    let dir = a.f.git.git_dir(&path).unwrap();
    let record = a.f.files.read(&record_path(&dir)).unwrap();
    let index = a.f.git.index_tree(&path).unwrap();
    for action in [widen_waiting, narrow_waiting] {
        assert!(matches!(action(a.f.git, folder_log!(a.f), &*a.f.files, &path, &paths(&["other"]), FOLDERS_WAIT),
            Err(FolderError::DifferentFolder { path: actual, .. }) if actual == path));
        assert_eq!(cone(&a.f, &path), paths(&["kit/zone"]));
        assert_eq!(a.f.files.read(&record_path(&dir)).unwrap(), record);
        assert_eq!(a.f.git.index_tree(&path).unwrap(), index);
        assert!(a.f.files.entry(&path.join("other/file")).unwrap().is_none());
    }
}

#[test]
fn zone_narrow_uses_caller_cone_and_widen_round_trips() {
    let f = Fixture::new();
    let path = f.top.join("zone");
    make_zone_folder_waiting(&setup(&f, &path), folder_log!(f), "red", &paths(&["kit/zone", "other"]), Some(&f.head), FOLDERS_WAIT).unwrap();
    let dir = f.git.git_dir(&path).unwrap();
    let record = f.files.read(&record_path(&dir)).unwrap();
    let narrowed = narrow_waiting(f.git, folder_log!(f), &*f.files, &path, &paths(&["needed/file", "Cargo.toml"]), FOLDERS_WAIT).unwrap();
    assert!(narrowed.changed);
    assert_eq!(narrowed.paths, paths(&["needed"]));
    assert_eq!(cone(&f, &path), narrowed.paths);
    let widened = widen_waiting(f.git, folder_log!(f), &*f.files, &path, &paths(&["kit/dependency/file"]), FOLDERS_WAIT).unwrap();
    assert!(widened.changed);
    assert_eq!(widened.paths, paths(&["kit/dependency", "needed"]));
    let again = narrow_waiting(f.git, folder_log!(f), &*f.files, &path, &paths(&["needed/file", "Cargo.toml"]), FOLDERS_WAIT).unwrap();
    assert!(again.changed);
    assert_eq!(again.paths, paths(&["needed"]));
    assert_eq!(cone(&f, &path), again.paths);
    assert_eq!(f.files.read(&record_path(&dir)).unwrap(), record);
    assert!(f.files.entry(&f.common.join("wuji/needs.jsonl")).unwrap().is_none());
}

#[test]
fn zone_narrow_repeated_with_a_nested_path_changes_nothing() {
    let f = Fixture::new();
    let path = f.top.join("zone");
    make_zone_folder_waiting(&setup(&f, &path), folder_log!(f), "red", &paths(&["kit/zone", "other"]), Some(&f.head), FOLDERS_WAIT).unwrap();
    let first = narrow_waiting(f.git, folder_log!(f), &*f.files, &path, &paths(&["kit", "kit/zone"]), FOLDERS_WAIT).unwrap();
    assert_eq!(first, ConeSet { paths: paths(&["kit"]), changed: true });
    assert_eq!(cone(&f, &path), paths(&["kit"]));
    let index = f.git.index_tree(&path).unwrap();
    f.git.fail_once("sparse_set", GitError::refusal(vec![], "sparse_set ran"));
    let again = narrow_waiting(f.git, folder_log!(f), &*f.files, &path, &paths(&["kit", "kit/zone"]), FOLDERS_WAIT);
    assert_eq!(again.ok(), Some(ConeSet { paths: paths(&["kit"]), changed: false }));
    assert_eq!(f.git.index_tree(&path).unwrap(), index);
    assert_eq!(cone(&f, &path), paths(&["kit"]));
}
