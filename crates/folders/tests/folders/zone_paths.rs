// codechi:test zit
use crate::maintenance_support::observe_folder;
use crate::support::{commit_paths, folder_log, set_ref, setup, write, Fixture};
use crate::{FOLDERS_WAIT, NO_WAIT};
use folders::make::read_folder_record;
use folders::record::record_path;
use folders::{
    make_request_folder_waiting, make_zone_folder_waiting, need_waiting, read_zone_merge, set_zone_merge,
    set_zone_paths_waiting,
};
use wuji_types::{
    FolderError, FolderKind, FolderMoveOutcome, FolderRecord, GitError, IndexTreeError, LockError, LockName, LockRecord,
    RecordedBase, RequestPartner,
};
use std::path::{Path, PathBuf};
use std::time::Duration;
use system_memory::Method;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRepo, LogOps};

fn paths(given: &[&str]) -> Vec<String> { given.iter().map(|path| (*path).into()).collect() }

fn zone_folder(given: &[&str]) -> (Fixture, PathBuf) {
    let f = Fixture::new();
    let path = f.top.join("folder");
    make_zone_folder_waiting(&setup(&f, &path), folder_log!(f), "red", &paths(given), Some(&f.head), FOLDERS_WAIT).unwrap();
    (f, path)
}

fn cone(f: &Fixture, folder: &Path) -> Vec<String> {
    f.git.sparse_list(folder).unwrap().iter().map(|path| path.to_string_lossy().into_owned()).collect()
}

struct Row {
    case: &'static str,
    made: &'static [&'static str],
    given: &'static [&'static str],
    recorded: &'static [&'static str],
    cone: &'static [&'static str],
    present: &'static [(&'static str, &'static str)],
    absent: &'static [&'static str],
}

#[test]
fn set_zone_paths_replaces_the_paths_clears_needed_sets_the_cone_and_a_repeat_changes_nothing() {
    let rows = [
        Row {
            case: "widen", made: &["kit/zone"], given: &["needed", "kit/dependency", "kit/zone/", "kit/zone"],
            recorded: &["kit/dependency", "kit/zone", "needed"], cone: &["kit/dependency", "kit/zone", "needed"],
            present: &[("kit/dependency/file", "dependency\n"), ("kit/zone/file", "zone\n"), ("needed/file", "needed\n")],
            absent: &["other/file"],
        },
        Row {
            case: "narrow", made: &["kit/dependency", "kit/zone"], given: &["kit/zone", "Cargo.toml"],
            recorded: &["Cargo.toml", "kit/zone"], cone: &["kit/zone"],
            present: &[("kit/zone/file", "zone\n"), ("Cargo.toml", "# root build file\n")],
            absent: &["kit/dependency/file", "needed/file", "other/file"],
        },
        Row {
            case: "no paths", made: &["kit/zone"], given: &[], recorded: &[], cone: &[],
            present: &[("Cargo.toml", "# root build file\n"), ("README", "root file\n")],
            absent: &["kit/dependency/file", "kit/zone/file", "needed/file", "other/file"],
        },
    ];
    for row in rows {
        let (f, path) = zone_folder(row.made);
        assert_eq!(need_waiting(f.git, folder_log!(f), &*f.files, &path, &["needed".into()], "test-actor", FOLDERS_WAIT).unwrap().record.needed_paths, ["needed"], "{}", row.case);
        let expected = FolderRecord {
            kind: FolderKind::Zone, zone: "red".into(), request: None, base: f.head.clone(),
            work_order_paths: paths(row.recorded), needed_paths: vec![], parent: None,
        };
        let record = set_zone_paths_waiting(f.git, folder_log!(f), &*f.files, &path, &paths(row.given), None, FOLDERS_WAIT).unwrap();
        assert_eq!(record, expected, "{}", row.case);
        let git_dir = f.git.git_dir(&path).unwrap();
        assert_eq!(read_folder_record(&*f.files, &git_dir).unwrap(), Some(expected), "{}", row.case);
        assert_folder(&f, &path, &row);
        let record_bytes = f.files.read(&record_path(&git_dir)).unwrap();
        let index = f.git.index_tree(&path).unwrap();
        assert_eq!(set_zone_paths_waiting(f.git, folder_log!(f), &*f.files, &path, &paths(row.given), None, FOLDERS_WAIT).unwrap(), record, "{}", row.case);
        assert_eq!(f.files.read(&record_path(&git_dir)).unwrap(), record_bytes, "{}", row.case);
        assert_eq!(f.git.index_tree(&path).unwrap(), index, "{}", row.case);
        assert_folder(&f, &path, &row);
    }
}

#[test]
fn set_zone_paths_status_failure_returns_git_without_changing_the_record() {
    let (f, path) = zone_folder(&["kit/zone"]);
    let record = record_path(&f.git.git_dir(&path).unwrap());
    let before = f.files.read(&record).unwrap().unwrap();
    let refusal = GitError::refusal(vec![], "status failed");
    f.git.fail_once("status_paths", refusal.clone());
    let result = set_zone_paths_waiting(f.git, folder_log!(f), &*f.files, &path, &paths(&["kit/dependency"]), None, FOLDERS_WAIT);
    assert!(matches!(result, Err(FolderError::Git(error)) if error == refusal));
    assert_eq!(f.files.read(&record).unwrap().unwrap(), before);
}

fn assert_folder(f: &Fixture, path: &Path, row: &Row) {
    assert_eq!(cone(f, path), row.cone, "{}", row.case);
    for (file, content) in row.present {
        assert_eq!(f.files.read(&path.join(file)).unwrap().unwrap(), content.as_bytes(), "{}: {file}", row.case);
    }
    for file in row.absent {
        assert!(f.files.entry(&path.join(file)).unwrap().is_none(), "{}: {file}", row.case);
    }
    let status = f.git.status_paths(path).unwrap();
    assert!(status.changed.is_empty() && status.untracked.is_empty(), "{}: {status:?}", row.case);
}

#[test]
fn set_zone_paths_naming_a_nested_file_added_after_the_base_sets_its_parent() {
    enum Setup { ZoneMoved, IndexAhead, Neither }
    enum Target { NoTarget, Head, Merge }
    for (case, setup, target) in [
        ("zone moved since base", Setup::ZoneMoved, Target::NoTarget),
        ("index ahead of HEAD", Setup::IndexAhead, Target::NoTarget),
        ("index holds the file, target lacks it", Setup::IndexAhead, Target::Head),
        ("target holds the file, HEAD and index lack it", Setup::Neither, Target::Merge),
    ] {
        let (f, path) = zone_folder(&["kit/zone"]);
        let file = "tests/runtime/integration/test_x.py";
        let m = commit_paths(f.git, &f.head, &[(file, Some(b"test content\n"))], "add nested file");
        match setup {
            Setup::ZoneMoved => set_ref(f.git, "refs/heads/zone/red", Some(&f.head), &m),
            Setup::IndexAhead => {
                let moved = f.git.folder_move_with_receipts(&path, &f.git.tree_of(&f.head).unwrap(), &f.git.tree_of(&m).unwrap(), &|_| false).unwrap();
                assert_eq!(moved, FolderMoveOutcome::Moved, "{case}");
            }
            Setup::Neither => {}
        }
        let target = match target {
            Target::NoTarget => None,
            Target::Head => Some(&f.head),
            Target::Merge => Some(&m),
        };
        let result = set_zone_paths_waiting(f.git, folder_log!(f), &*f.files, &path, &paths(&["kit/zone", file]), target, FOLDERS_WAIT);
        assert!(result.is_ok(), "{case}: {result:?}");
        assert_eq!(result.unwrap().work_order_paths, ["kit/zone", "tests/runtime/integration/test_x.py"], "{case}");
        assert_eq!(cone(&f, &path), ["kit/zone", "tests/runtime/integration"], "{case}");
    }
}

#[test]
fn zone_merge_survives_path_changes_and_need_and_can_be_removed() {
    let (f, path) = zone_folder(&["kit/zone"]);
    let dir = f.git.git_dir(&path).unwrap();
    let file = record_path(&dir);
    let merge = RecordedBase { base: f.head.clone(), partners: vec![RequestPartner {
        zone: "partner".into(), request: None, tip: f.head.clone(),
    }] };
    let original = f.files.read(&file).unwrap();
    set_zone_merge(f.git, &*f.files, &path, Some(&merge)).unwrap();
    assert_eq!(read_zone_merge(&*f.files, &dir).unwrap(), Some(merge.clone()));
    set_zone_merge(f.git, &*f.files, &path, None).unwrap();
    assert_eq!(f.files.read(&file).unwrap(), original);
    set_zone_merge(f.git, &*f.files, &path, Some(&merge)).unwrap();
    set_zone_paths_waiting(f.git, folder_log!(f), &*f.files, &path, &paths(&["kit/dependency"]), None, FOLDERS_WAIT).unwrap();
    assert_eq!(read_zone_merge(&*f.files, &dir).unwrap(), Some(merge.clone()));
    need_waiting(f.git, folder_log!(f), &*f.files, &path, &["needed".into()], "test-actor", FOLDERS_WAIT).unwrap();
    assert_eq!(read_zone_merge(&*f.files, &dir).unwrap(), Some(merge.clone()));
    set_zone_merge(f.git, &*f.files, &path, None).unwrap();
    let without_merge = f.files.read(&file).unwrap();
    assert_eq!(read_zone_merge(&*f.files, &dir).unwrap(), None);
    set_zone_merge(f.git, &*f.files, &path, Some(&merge)).unwrap();
    set_zone_merge(f.git, &*f.files, &path, None).unwrap();
    assert_eq!(f.files.read(&file).unwrap(), without_merge);

    let request = f.top.join("request");
    make_request_folder_waiting(&setup(&f, &request), folder_log!(f), "red", "one", &paths(&["kit/zone"]), FOLDERS_WAIT).unwrap();
    let request_file = record_path(&f.git.git_dir(&request).unwrap());
    let before = f.files.read(&request_file).unwrap();
    assert!(matches!(set_zone_merge(f.git, &*f.files, &request, Some(&merge)), Err(FolderError::DifferentFolder { .. })));
    assert_eq!(f.files.read(&request_file).unwrap(), before);
}

#[test]
fn set_zone_merge_moves_neither_head_nor_index_nor_files() {
    let (f, path) = zone_folder(&["kit/zone"]);
    let dir = f.git.git_dir(&path).unwrap();
    let tip = commit_paths(f.git, &f.head, &[("kit/zone/file", Some(b"partner\n"))], "partner work");
    let merge = RecordedBase { base: tip.clone(), partners: vec![RequestPartner { zone: "partner".into(), request: None, tip }] };
    let state = || {
        let files: Vec<_> = f.files.tree().into_iter().filter(|(file, _)| file.starts_with(&path)).collect();
        (f.git.head(&path).unwrap(), f.git.index_tree(&path).unwrap(), files)
    };
    let before = state();
    for given in [Some(&merge), None] {
        set_zone_merge(f.git, &*f.files, &path, given).unwrap();
        assert_eq!(read_zone_merge(&*f.files, &dir).unwrap().as_ref(), given);
        assert_eq!(state(), before, "{given:?}");
    }
}

#[test]
fn an_interrupted_cone_change_keeps_the_new_record_and_the_repeat_sets_the_cone_without_rewriting_it() {
    let (f, path) = zone_folder(&["kit/zone"]);
    let dir = f.git.git_dir(&path).unwrap();
    let set = || set_zone_paths_waiting(f.git, folder_log!(f), &*f.files, &path, &paths(&["kit/dependency"]), None, FOLDERS_WAIT);
    f.git.fail_once("sparse_set", GitError::refusal(vec![], "interrupted cone change"));
    let interrupted = set();
    assert!(matches!(interrupted, Err(FolderError::Git(_))), "{interrupted:?}");
    let record = read_folder_record(&*f.files, &dir).unwrap().unwrap();
    assert_eq!(record.work_order_paths, ["kit/dependency"]);
    assert_eq!(cone(&f, &path), ["kit/zone"]);
    f.files.fail_once(Method::Rename, std::io::Error::other("the repeat rewrote the record"));
    assert_eq!(set().unwrap(), record);
    assert_eq!(cone(&f, &path), ["kit/dependency"]);
    assert_eq!(f.files.read(&path.join("kit/dependency/file")).unwrap().unwrap(), b"dependency\n");
}

#[test]
fn a_held_folders_lock_refuses_set_zone_paths_before_the_record_changes() {
    let (f, path) = zone_folder(&["kit/zone"]);
    let dir = f.git.git_dir(&path).unwrap();
    let before = observe_folder(&f, &path, &dir);
    let holder = LockRecord { start: None, pid: 42, host: "other-host".into(), key: "other-command".into(), since: 123 };
    f.log.hold_lock(&LockName::Folders, holder.clone());
    let result = set_zone_paths_waiting(f.git, folder_log!(f), &*f.files, &path, &paths(&["kit/dependency"]), None, NO_WAIT);
    assert!(matches!(&result, Err(FolderError::Lock(LockError::Held { holder: actual, .. })) if *actual == holder), "{result:?}");
    assert_eq!(observe_folder(&f, &path, &dir), before);
    assert_eq!(cone(&f, &path), ["kit/zone"]);
}

#[test]
fn a_record_removed_before_the_checkout_is_removed_meanwhile_with_the_cone_untouched() {
    let (f, path) = zone_folder(&["kit/zone"]);
    let record = record_path(&f.git.git_dir(&path).unwrap());
    let files = || f.files.tree().into_iter().filter(|(file, _)| file.starts_with(&path)).collect::<Vec<_>>();
    let before = files();
    f.files.vanish_before_read(&record, 2);
    let result = set_zone_paths_waiting(f.git, folder_log!(f), &*f.files, &path, &paths(&["kit/dependency"]), None, FOLDERS_WAIT);
    assert!(matches!(&result, Err(FolderError::RemovedMeanwhile { folder }) if folder == &path), "{result:?}");
    assert_eq!(f.files.read(&record).unwrap(), None);
    assert_eq!(cone(&f, &path), ["kit/zone"]);
    assert_eq!(files(), before);
}

#[test]
fn work_under_a_dropped_path_stays_on_disk_after_a_narrow() {
    let (f, path) = zone_folder(&["kit/dependency", "kit/zone"]);
    write(&f, &path, "kit/dependency/file", b"unsaved work\n");
    let record = set_zone_paths_waiting(f.git, folder_log!(f), &*f.files, &path, &paths(&["kit/zone"]), None, FOLDERS_WAIT).unwrap();
    assert_eq!(record.work_order_paths, ["kit/zone"]);
    assert_eq!(cone(&f, &path), ["kit/zone"]);
    assert_eq!(f.files.read(&path.join("kit/dependency/file")).unwrap().unwrap(), b"unsaved work\n");
}

#[test]
fn a_request_folder_is_refused_as_a_different_folder_with_record_and_cone_unchanged() {
    let f = Fixture::new();
    set_ref(f.git, "refs/heads/zone/red", None, &f.head);
    let path = f.top.join("folder");
    let made = make_request_folder_waiting(&setup(&f, &path), folder_log!(f), "red", "one", &paths(&["kit/zone"]), FOLDERS_WAIT).unwrap();
    let git_dir = f.git.git_dir(&path).unwrap();
    let record = f.files.read(&record_path(&git_dir)).unwrap();
    match set_zone_paths_waiting(f.git, folder_log!(f), &*f.files, &path, &paths(&["kit/dependency", "kit/zone"]), None, FOLDERS_WAIT) {
        Err(FolderError::DifferentFolder { path: actual, existing }) => {
            assert_eq!(actual, path);
            assert_eq!(existing, made);
        }
        other => panic!("expected DifferentFolder: {other:?}"),
    }
    assert_eq!(f.files.read(&record_path(&git_dir)).unwrap(), record);
    assert_eq!(cone(&f, &path), ["kit/zone"]);
    assert!(f.files.entry(&path.join("kit/dependency/file")).unwrap().is_none());
}

#[test]
fn a_plain_worktree_with_no_record_is_refused_as_not_a_folder_without_a_record_written() {
    let f = Fixture::new();
    let plain = f.top.join("plain");
    f.git.worktree_add(&plain, &f.head, None).unwrap();
    let result = set_zone_paths_waiting(f.git, folder_log!(f), &*f.files, &plain, &paths(&["kit/zone"]), None, FOLDERS_WAIT);
    assert!(matches!(result, Err(FolderError::NotAFolder { .. })), "{result:?}");
    let merge = RecordedBase { base: f.head.clone(), partners: vec![RequestPartner {
        zone: "partner".into(), request: None, tip: f.head.clone(),
    }] };
    let result = set_zone_merge(f.git, &*f.files, &plain, Some(&merge));
    assert!(matches!(&result, Err(FolderError::NotAFolder { path, .. }) if path == &plain), "{result:?}");
    assert!(f.files.entry(&record_path(&f.git.git_dir(&plain).unwrap())).unwrap().is_none());
    assert!(f.files.entry(&plain.join("kit/zone/file")).unwrap().is_none());
}

#[test]
fn a_zone_folder_with_unmerged_entries_is_refused_as_not_saved_with_record_cone_and_files_unchanged() {
    let (f, path) = zone_folder(&["kit/zone"]);
    write(&f, &path, "kit/zone/conflict", b"zone side\n");
    f.git.mark_unmerged(&path, &["kit/zone/conflict"]).unwrap();
    let git_dir = f.git.git_dir(&path).unwrap();
    let unmerged = Err(IndexTreeError::Unmerged { paths: vec!["kit/zone/conflict".into()] });
    assert_eq!(f.git.index_tree(&path), unmerged);
    let record = f.files.read(&record_path(&git_dir)).unwrap();
    let conflict = f.files.read(&path.join("kit/zone/conflict")).unwrap();
    assert_eq!(conflict.as_deref(), Some(&b"zone side\n"[..]));
    match set_zone_paths_waiting(f.git, folder_log!(f), &*f.files, &path, &paths(&["kit/dependency", "kit/zone"]), None, FOLDERS_WAIT) {
        Err(FolderError::NotSaved { path: actual }) => assert_eq!(actual, path),
        other => panic!("expected NotSaved: {other:?}"),
    }
    assert_eq!(f.files.read(&record_path(&git_dir)).unwrap(), record);
    assert_eq!(f.git.index_tree(&path), unmerged);
    assert_eq!(f.files.read(&path.join("kit/zone/conflict")).unwrap(), conflict);
    assert_eq!(cone(&f, &path), ["kit/zone"]);
    assert!(f.files.entry(&path.join("kit/dependency/file")).unwrap().is_none());
    f.log.with_lock_waiting(&LockName::Folders, "check-release", Duration::ZERO, || Ok::<_, ()>(())).unwrap();
}
