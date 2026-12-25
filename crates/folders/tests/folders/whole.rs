// codechi:test zit
use super::attempt_support::{try_ref, trysnap_ref};
use super::maintenance_support::{records, ACTOR};
use crate::support::{commit, commit_paths, folder_log, set_ref, setup, write, Fixture};
use folders::make::read_folder_record;
use folders::{
    make_attempts_waiting, make_request_folder_waiting, make_zone_folder_waiting, narrow_waiting, need_waiting,
    need_records, remake_orphans, set_zone_paths_waiting, widen_waiting,
};
use wuji_types::{FolderError, FsEntryKind, GitError, Oid, StatusPaths};
use crate::FOLDERS_WAIT;
use folders::record::record_path;
use std::path::{Path, PathBuf};
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRepo};

fn fixture() -> Fixture {
    let mut f = Fixture::new();
    write(&f, &f.top, "src/file", b"source\n");
    write(&f, &f.top, "sub/file", b"sub\n");
    f.head = commit(&f, &f.top, "add whole tree paths");
    f
}

fn zone(f: &Fixture, path: &Path, paths: &[String]) {
    make_zone_folder_waiting(&setup(f, path), folder_log!(f), "red", paths, Some(&f.head), FOLDERS_WAIT).unwrap();
}

fn request(f: &Fixture, path: &Path) {
    set_ref(f.git, "refs/heads/zone/red", None, &f.head);
    make_request_folder_waiting(&setup(f, path), folder_log!(f), "red", "one", &[".".into()], FOLDERS_WAIT).unwrap();
}

fn files(f: &Fixture, root: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut dirs = vec![root.to_owned()];
    while let Some(dir) = dirs.pop() {
        for name in f.files.list(&dir).unwrap().unwrap() {
            let path = dir.join(name);
            if path == root.join(".git") { continue; }
            if f.files.entry(&path).unwrap().unwrap().kind == FsEntryKind::Folder {
                dirs.push(path);
            } else {
                found.push(path.strip_prefix(root).unwrap().to_owned());
            }
        }
    }
    found.sort();
    found
}

#[test]
fn repeat_finishes_interrupted_whole_zone_and_request_fill() {
    for request in [false, true] {
        let f = fixture();
        if request { set_ref(f.git, "refs/heads/zone/red", None, &f.head); }
        let path = f.top.join("folder");
        let s = setup(&f, &path);
        let paths = [".".into()];
        let make = || if request {
            make_request_folder_waiting(&s, folder_log!(f), "red", "one", &paths, FOLDERS_WAIT)
        } else {
            make_zone_folder_waiting(&s, folder_log!(f), "red", &paths, Some(&f.head), FOLDERS_WAIT)
        };
        f.git.fail_once("sparse_off", GitError::refusal(vec![], "interrupted fill"));
        assert!(matches!(make(), Err(FolderError::Git(_))));
        let git_dir = f.git.git_dir(&path).unwrap();
        let before_record = read_folder_record(&*f.files, &git_dir).unwrap().unwrap();
        assert_eq!(before_record.work_order_paths, ["."]);
        let record_bytes = f.files.read(&record_path(&git_dir)).unwrap().unwrap();
        assert!(f.files.entry(&path.join("sub/file")).unwrap().is_none());
        let before_log = records(&f);
        assert_eq!(before_log.len(), 2);
        f.git.fail_once("sparse_off", GitError::refusal(vec![], "interrupted refill"));
        assert!(matches!(make(), Err(FolderError::Git(_))));
        assert_eq!(make().unwrap(), before_record);
        assert_eq!(f.files.read(&path.join("sub/file")).unwrap().unwrap(), b"sub\n");
        assert_eq!(f.files.read(&record_path(&git_dir)).unwrap().unwrap(), record_bytes);
        assert_eq!(records(&f), before_log);
        assert_eq!(f.git.worktree_list().unwrap().len(), 2);
        assert!(!f.git.is_sparse(&path).unwrap());
    }
}

#[test]
fn make_zone_whole_and_repeat() {
    let f = fixture();
    let path = f.top.join("zone-folder");
    let s = setup(&f, &path);
    let made = make_zone_folder_waiting(&s, folder_log!(f), "red", &[".".into()], Some(&f.head), FOLDERS_WAIT).unwrap();
    assert_eq!(made.work_order_paths, ["."]);
    assert!(!f.git.is_sparse(&path).unwrap());
    f.git.worktree_fill(&path).unwrap();
    write(&f, &path, "sub/file", b"local edit\n");
    assert_eq!(make_zone_folder_waiting(&s, folder_log!(f), "red", &[".".into()], Some(&f.head), FOLDERS_WAIT).unwrap(), made);
    assert_eq!(f.files.read(&path.join("sub/file")).unwrap().unwrap(), b"local edit\n");
    assert_eq!(f.git.status_paths(&path).unwrap(), StatusPaths {
        changed: vec!["sub/file".into()], ..StatusPaths::default()
    });
    assert!(!f.git.is_sparse(&path).unwrap());
}

#[test]
fn make_request_whole_and_repeat() {
    let f = fixture();
    set_ref(f.git, "refs/heads/zone/red", None, &f.head);
    let path = f.top.join("request-folder");
    let s = setup(&f, &path);
    let made = make_request_folder_waiting(&s, folder_log!(f), "red", "one", &["./".into()], FOLDERS_WAIT).unwrap();
    assert_eq!(made.work_order_paths, ["."]);
    assert!(!f.git.is_sparse(&path).unwrap());
    f.git.worktree_fill(&path).unwrap();
    write(&f, &path, "sub/file", b"local edit\n");
    assert_eq!(make_request_folder_waiting(&s, folder_log!(f), "red", "one", &["./".into()], FOLDERS_WAIT).unwrap(), made);
    assert_eq!(f.files.read(&path.join("sub/file")).unwrap().unwrap(), b"local edit\n");
    assert_eq!(f.git.status_paths(&path).unwrap(), StatusPaths {
        changed: vec!["sub/file".into()], ..StatusPaths::default()
    });
    assert!(!f.git.is_sparse(&path).unwrap());
}

#[test]
fn make_attempts_whole() {
    let f = fixture();
    let path = f.top.join("request-folder");
    request(&f, &path);
    let records = make_attempts_waiting(&setup(&f, &path), folder_log!(f), "red", "one", &[".".into()], 1, FOLDERS_WAIT).unwrap();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].work_order_paths, ["."]);
    assert!(!f.git.is_sparse(&path.join("try-1")).unwrap());
}

#[test]
fn remake_orphans_whole_attempt_keeps_files_and_index() {
    let f = fixture();
    let path = f.top.join("request-folder");
    request(&f, &path);
    make_attempts_waiting(&setup(&f, &path), folder_log!(f), "red", "one", &[".".into()], 1, FOLDERS_WAIT).unwrap();
    let attempt = path.join("try-1");
    f.git.worktree_fill(&attempt).unwrap();
    write(&f, &attempt, "src/file", b"saved in snapshot\n");
    let snap = commit_paths(f.git, &f.head, &[("src/file", Some(b"saved in snapshot\n"))], "snapshot");
    set_ref(f.git, &trysnap_ref(1), None, &snap);
    write(&f, &attempt, "sub/file", b"local edit\n");
    let before = files(&f, &attempt);
    set_ref(f.git, &try_ref(1), Some(&f.head), &Oid::parse(&"0".repeat(40)).unwrap());
    let remade = remake_orphans(f.git, folder_log!(f), &*f.files, "red", "one", ACTOR, FOLDERS_WAIT).unwrap();
    assert_eq!(remade, [attempt.clone()]);
    assert_eq!(f.git.index_tree(&attempt).unwrap(), f.git.tree_of(&snap).unwrap());
    assert_eq!(f.files.read(&attempt.join("src/file")).unwrap().unwrap(), b"saved in snapshot\n");
    assert_eq!(f.files.read(&attempt.join("sub/file")).unwrap().unwrap(), b"local edit\n");
    assert_eq!(files(&f, &attempt), before);
    assert!(!f.git.is_sparse(&attempt).unwrap());
    assert_eq!(f.git.status_paths(&attempt).unwrap(), StatusPaths {
        changed: vec!["sub/file".into()], ..StatusPaths::default()
    });
    write(&f, &attempt, "sub/file", b"sub\n");
    assert_eq!(f.git.status_paths(&attempt).unwrap(), StatusPaths::default());
}

#[test]
fn widen_whole() {
    let f = fixture();
    let path = f.top.join("request-folder");
    request(&f, &path);
    f.git.worktree_fill(&path).unwrap();
    let record = record_path(&f.git.git_dir(&path).unwrap());
    let before = f.files.read(&record).unwrap().unwrap();
    let result = widen_waiting(f.git, folder_log!(f), &*f.files, &path, &["sub".into()], FOLDERS_WAIT).unwrap();
    assert_eq!(result.paths, ["."]);
    assert!(!result.changed);
    match widen_waiting(f.git, folder_log!(f), &*f.files, &path, &[".".into()], FOLDERS_WAIT) {
        Err(FolderError::Plan(e)) => assert!(e.reason.contains("\".\""), "{}", e.reason),
        other => panic!("expected Plan, got {other:?}"),
    }
    assert_eq!(f.files.read(&record).unwrap().unwrap(), before);
    assert_eq!(f.git.status_paths(&path).unwrap(), StatusPaths::default());
    assert!(!f.git.is_sparse(&path).unwrap());
}

#[test]
fn need_whole() {
    let f = fixture();
    let path = f.top.join("request-folder");
    request(&f, &path);
    f.git.worktree_fill(&path).unwrap();
    let result = need_waiting(f.git, folder_log!(f), &*f.files, &path, &["sub".into()], "test-actor", FOLDERS_WAIT).unwrap();
    assert_eq!(result.record.needed_paths, ["sub"]);
    let log = need_records(f.git, &*f.files).unwrap();
    assert_eq!(log.unreadable, 0);
    assert_eq!(log.records.len(), 1);
    assert_eq!(log.records[0].path, "sub");
    assert_eq!(log.records[0].actor, "test-actor");
    assert_eq!(f.files.read(&f.common.join("wuji/needs.jsonl")).unwrap().unwrap().iter().filter(|&&b| b == b'\n').count(), 1);
    let record = record_path(&f.git.git_dir(&path).unwrap());
    let before = f.files.read(&record).unwrap().unwrap();
    match need_waiting(f.git, folder_log!(f), &*f.files, &path, &[".".into()], "test-actor", FOLDERS_WAIT) {
        Err(FolderError::Plan(e)) => assert!(e.reason.contains("\".\""), "{}", e.reason),
        other => panic!("expected Plan, got {other:?}"),
    }
    assert_eq!(f.files.read(&record).unwrap().unwrap(), before);
    assert_eq!(f.git.status_paths(&path).unwrap(), StatusPaths::default());
    assert!(!f.git.is_sparse(&path).unwrap());
}

#[test]
fn narrow_whole_request_and_zone() {
    for (is_zone, given) in [(false, vec![]), (true, vec![".".into()])] {
        let f = fixture();
        let path = f.top.join("folder");
        if is_zone { zone(&f, &path, &[".".into()]); } else { request(&f, &path); }
        f.git.worktree_fill(&path).unwrap();
        let result = narrow_waiting(f.git, folder_log!(f), &*f.files, &path, &given, FOLDERS_WAIT).unwrap();
        assert_eq!(result.paths, ["."], "zone={is_zone}");
        assert!(!result.changed, "zone={is_zone}");
        assert_eq!(f.git.status_paths(&path).unwrap(), StatusPaths::default());
        assert!(!f.git.is_sparse(&path).unwrap());
    }
}

#[test]
fn widen_of_a_whole_folder_refuses_a_path_not_in_the_repository() {
    let f = fixture();
    let path = f.top.join("folder");
    zone(&f, &path, &[".".into()]);
    match widen_waiting(f.git, folder_log!(f), &*f.files, &path, &["sub".into(), "missing/file".into()], FOLDERS_WAIT) {
        Err(FolderError::Plan(e)) => assert!(e.reason.contains("missing/file"), "{}", e.reason),
        other => panic!("expected Plan, got {other:?}"),
    }
}

#[test]
fn narrow_sparse_zone_to_dot_turns_it_whole_and_keeps_edits_and_record() {
    let f = fixture();
    let path = f.top.join("folder");
    zone(&f, &path, &["src".into()]);
    assert!(f.git.is_sparse(&path).unwrap());
    write(&f, &path, "src/file", b"local edit\n");
    let record = record_path(&f.git.git_dir(&path).unwrap());
    let before = f.files.read(&record).unwrap().unwrap();
    let result = narrow_waiting(f.git, folder_log!(f), &*f.files, &path, &[".".into()], FOLDERS_WAIT).unwrap();
    assert_eq!(result.paths, ["."]);
    assert!(result.changed);
    assert!(!f.git.is_sparse(&path).unwrap());
    assert_eq!(f.files.read(&path.join("sub/file")).unwrap().unwrap(), b"sub\n");
    assert_eq!(f.files.read(&path.join("src/file")).unwrap().unwrap(), b"local edit\n");
    assert_eq!(f.files.read(&record).unwrap().unwrap(), before);
}

#[test]
fn narrow_whole_zone_to_sparse_keeps_record() {
    let f = fixture();
    let path = f.top.join("folder");
    zone(&f, &path, &[".".into()]);
    let record = record_path(&f.git.git_dir(&path).unwrap());
    let before = f.files.read(&record).unwrap().unwrap();
    let result = narrow_waiting(f.git, folder_log!(f), &*f.files, &path, &["src".into()], FOLDERS_WAIT).unwrap();
    assert_eq!(result.paths, ["src"]);
    assert!(result.changed);
    assert!(f.git.is_sparse(&path).unwrap());
    assert_eq!(f.git.sparse_list(&path).unwrap(), [PathBuf::from("src")]);
    assert_eq!(f.files.read(&path.join("src/file")).unwrap().unwrap(), b"source\n");
    assert!(f.files.entry(&path.join("sub/file")).unwrap().is_none());
    assert_eq!(f.files.read(&record).unwrap().unwrap(), before);
}

#[test]
fn repeat_whole_zone_make_preserves_narrowed_cone() {
    let f = fixture();
    let path = f.top.join("folder");
    zone(&f, &path, &[".".into()]);
    let record = record_path(&f.git.git_dir(&path).unwrap());
    let before = f.files.read(&record).unwrap().unwrap();
    narrow_waiting(f.git, folder_log!(f), &*f.files, &path, &["src".into()], FOLDERS_WAIT).unwrap();
    let before_files = files(&f, &path);

    let result = make_zone_folder_waiting(
        &setup(&f, &path), folder_log!(f), "red", &[".".into()], Some(&f.head), FOLDERS_WAIT,
    ).unwrap();
    assert_eq!(result.work_order_paths, ["."]);
    assert_eq!(f.files.read(&record).unwrap().unwrap(), before);
    assert_eq!(files(&f, &path), before_files);
    assert!(f.git.is_sparse(&path).unwrap());
    assert_eq!(f.git.sparse_list(&path).unwrap(), [PathBuf::from("src")]);
    assert_eq!(f.files.read(&path.join("src/file")).unwrap().unwrap(), b"source\n");
    assert!(f.files.entry(&path.join("sub/file")).unwrap().is_none());
}

#[test]
fn set_zone_paths_whole_to_whole_keeps_files() {
    let f = fixture();
    let path = f.top.join("folder");
    zone(&f, &path, &[".".into()]);
    let record = record_path(&f.git.git_dir(&path).unwrap());
    let before = f.files.read(&record).unwrap().unwrap();
    f.git.worktree_fill(&path).unwrap();
    let before_files = files(&f, &path);
    write(&f, &path, "sub/file", b"local edit\n");
    let result = set_zone_paths_waiting(f.git, folder_log!(f), &*f.files, &path, &[".".into()], None, FOLDERS_WAIT).unwrap();
    assert_eq!(result.work_order_paths, ["."]);
    assert_eq!(f.files.read(&record).unwrap().unwrap(), before);
    assert_eq!(f.files.read(&path.join("sub/file")).unwrap().unwrap(), b"local edit\n");
    assert_eq!(files(&f, &path), before_files);
    assert!(!f.git.is_sparse(&path).unwrap());
}

#[test]
fn set_zone_paths_to_whole_preserves_edits_and_repeat() {
    let f = fixture();
    let path = f.top.join("folder");
    zone(&f, &path, &["src".into()]);
    write(&f, &path, "src/file", b"local edit\n");
    let record = record_path(&f.git.git_dir(&path).unwrap());
    let result = set_zone_paths_waiting(f.git, folder_log!(f), &*f.files, &path, &[".".into()], None, FOLDERS_WAIT).unwrap();
    assert_eq!(result.work_order_paths, ["."]);
    assert!(!f.git.is_sparse(&path).unwrap());
    assert_eq!(f.files.read(&path.join("src/file")).unwrap().unwrap(), b"local edit\n");
    let before_files = files(&f, &path);
    assert_eq!(f.files.read(&path.join("README")).unwrap().unwrap(), b"root file\n");
    let before_contents: Vec<_> = before_files.iter().map(|file| f.files.read(&path.join(file)).unwrap().unwrap()).collect();
    let before_record = f.files.read(&record).unwrap().unwrap();
    assert_eq!(set_zone_paths_waiting(f.git, folder_log!(f), &*f.files, &path, &[".".into()], None, FOLDERS_WAIT).unwrap(), result);
    assert_eq!(f.files.read(&record).unwrap().unwrap(), before_record);
    assert_eq!(files(&f, &path), before_files);
    for (file, contents) in before_files.iter().zip(before_contents) {
        assert_eq!(f.files.read(&path.join(file)).unwrap().unwrap(), contents);
    }
    assert_eq!(f.files.read(&path.join("src/file")).unwrap().unwrap(), b"local edit\n");
    assert!(!f.git.is_sparse(&path).unwrap());
}

#[test]
fn set_zone_paths_from_whole_to_sparse() {
    let f = fixture();
    let path = f.top.join("folder");
    zone(&f, &path, &[".".into()]);
    let record = set_zone_paths_waiting(f.git, folder_log!(f), &*f.files, &path, &["src".into()], None, FOLDERS_WAIT).unwrap();
    assert_eq!(record.work_order_paths, ["src"]);
    assert_eq!(f.git.sparse_list(&path).unwrap(), [PathBuf::from("src")]);
    assert_eq!(f.files.read(&path.join("src/file")).unwrap().unwrap(), b"source\n");
    assert!(f.files.entry(&path.join("sub/file")).unwrap().is_none());
}

#[test]
fn make_zone_with_no_paths_holds_only_root_files() {
    let f = fixture();
    let path = f.top.join("folder");
    let record = make_zone_folder_waiting(&setup(&f, &path), folder_log!(f), "red", &[], Some(&f.head), FOLDERS_WAIT).unwrap();
    assert!(record.work_order_paths.is_empty());
    assert_eq!(files(&f, &path), ["Cargo.toml", "README"].map(PathBuf::from));
    assert!(f.git.is_sparse(&path).unwrap());
    assert!(f.git.sparse_list(&path).unwrap().is_empty());
    assert_eq!(f.git.status_paths(&path).unwrap(), StatusPaths::default());
}
